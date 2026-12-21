//! Browser open-party bridge. Game simulation remains in Bevy. Network data
//! cannot supply an asset path, console command, file name or arbitrary save.
use bevy::prelude::*;
use bevy::gltf::Gltf;
use crate::{game::{self,AppState,Class},hero,models,names,fight,saves};
use opensacred_data::archive::web::party;
use serde_json::{Value,json};

#[derive(Component)]
struct Peer {
    id: String,
    class: Class,
    goal: Vec3,
    yaw: Quat,
    moving: bool,
    animation: Option<(Handle<AnimationGraph>,Vec<AnimationNodeIndex>)>,
}
#[derive(Resource,Default)]
struct Session {
    active:bool,

    tick:f64,
    leader:bool,
    joined:bool,
    stem:String,
}

pub fn install(app:&mut App) {
    app.init_resource::<Session>()
        .add_systems(Last,(hits,exchange,animate).chain())
        .add_systems(OnExit(AppState::InGame),clear);
}
fn clear(mut commands:Commands, peers:Query<Entity,With<Peer>>,mut session:ResMut<Session>) {
    for e in &peers {commands.entity(e).try_despawn();}
    if session.active {
        party("left");
        *session=Session::default();
    }
}
fn hits(mut reader:MessageReader<fight::Struck>,session:Res<Session>,
    bodies:Query<(),With<hero::Body>>,targets:Query<(&names::Named,&Transform),With<crate::npcs::Npc>>) {
    for hit in reader.read() {
        if !session.active || hit.damage==0 || !hit.attacker.is_some_and(|e| bodies.contains(e)) {continue}
        if let Ok((names::Named(names::Id::Placed(id)),at))=targets.get(hit.target) {
            party(&json!({"hit":[id,hit.damage,at.translation.x,at.translation.z]}).to_string());
        }
    }
}

fn start(world:&mut World, v:&Value)->anyhow::Result<()> {
    use opensacred_rules::drops::Difficulty;
    let mut class:Class=serde_json::from_value(v["class"].clone())?;
    let leader:Class=serde_json::from_value(v["leader"].clone())?;
    let host=v["host"]==true;
    let stem=format!("NET{}",v["key"].as_u64().unwrap_or(0));
    let mut name=v["name"].as_str().unwrap_or("Hero").chars().take(20).collect::<String>();
    let chosen=v["slot"].as_u64().filter(|i|*i<9).map(|i|i as u8);
    if host && v["resume"]==true {
        saves::load(world,&stem)?;
    }else{
        if let Some(slot)=chosen {
            let dir=crate::exports::directory(world).ok_or_else(||anyhow::anyhow!("heroes"))?;
            let ch=crate::exports::read(&crate::exports::file(&dir,slot))?;
            class=ch.class;
            name=ch.name;
        }
        let tree=if v["underworld"]==true {leader.underworld_tree()} else {leader.tree().to_string()};
        world.insert_resource(game::Request(game::NewGame{
            class:Some(class),name:Some(name),chosen,tree:Some(tree),
            difficulty:Some(if v["silver"]==true {Difficulty::Silver}else{Difficulty::Bronze}),
            ..Default::default()
        }));
        world.resource_mut::<NextState<AppState>>().set(AppState::Loading);
    }
    world.insert_resource(Session{active:true,leader:host,stem,..default()});
    Ok(())
}
fn checkpoint(world:&mut World) -> anyhow::Result<()> {
    let session=world.resource::<Session>();
    let stem=session.stem.clone();
    let host=session.leader;
    if saves::saving(world) || !world.get_resource::<hero::Ready>().is_some_and(|r|r.0) {
        anyhow::bail!("not ready")
    }
    if host {saves::save_in(world,&stem,"OpenNet")?;}
    let (_,character,_)=saves::gather(world,"OpenNet",&mut crate::names::Refs::default())?;
    let path=std::path::PathBuf::from(format!("profile/party/{stem}.ron"));
    let temp=path.with_extension("ron.partial");
    let fs_text=saves::text_of(&character)?;
    opensacred_data::archive::web::write(&temp,fs_text)?;
    opensacred_data::archive::web::rename(&temp,&path)?;
    Ok(())
}
fn exchange(world:&mut World) {
    let now=world.resource::<Time<Real>>().elapsed_secs_f64();
    let state=*world.resource::<State<AppState>>().get();
    let session=world.resource::<Session>();
    if now-session.tick<0.075 || state==AppState::Loading {return}
    let active=session.active;
    world.resource_mut::<Session>().tick=now;
    if state==AppState::Menu && !active {
        let reply=party("poll");
        if !reply.is_empty() && let Ok(v)=serde_json::from_str::<Value>(&reply)
            && let Err(e)=start(world,&v) {party(&json!({"error":e.to_string()}).to_string());}
        return
    }
    if !active || state!=AppState::InGame || !world.get_resource::<hero::Ready>().is_some_and(|r|r.0) {return}
    let mut q=world.query::<(Entity,&Transform,&hero::Body,&fight::Health)>();
    let Some((me,t,body,h))=q.iter(world).next() else{return};
    let p=t.translation;
    let class=world.resource::<game::Request>().0.class.unwrap_or_default();
    let msg=json!({"pos":[p.x,p.y,p.z,t.rotation.to_euler(EulerRot::YXZ).0,
        body.moving().is_some(),h.current,h.most,h.level],"class":class});
    let raw=party(&msg.to_string());
    let Ok(reply)=serde_json::from_str::<Value>(&raw) else{return};
    if reply["save"]==true {
        let result=checkpoint(world);
        party(&json!({"saved":result.is_ok(),"problem":result.err().map(|e|e.to_string())}).to_string());
    }
    if reply["stop"]==true {
        world.resource_mut::<NextState<AppState>>().set(AppState::Menu);
        return
    }
    let Some(players)=reply["players"].as_array() else{return};
    let mut seen=Vec::new();
    for peer in players.iter().take(3) {
        let Some(id)=peer["id"].as_str() else{continue};
        let Ok(kind)=serde_json::from_value::<Class>(peer["class"].clone()) else{continue};
        let a=&peer["pos"];
        let num=|i:usize|a[i].as_f64().unwrap_or(0.0) as f32;
        let goal=Vec3::new(num(0),num(1),num(2));
        if !goal.is_finite() || goal.abs().max_element()>500000.0 {continue}
        let yaw=Quat::from_rotation_y(num(3));
        let moving=a[4]==true;
        if peer["host"]==true && !world.resource::<Session>().leader &&
            (!world.resource::<Session>().joined || reply["follow"]==true) {
            let mut actors=world.query::<(&mut Transform,&mut hero::Body)>();
            if let Ok((mut at,mut b))=actors.get_mut(world,me){
                b.teleport(&mut at,goal+Vec3::X*54.0);
            }
            world.resource_mut::<Session>().joined=true;
        }
        if goal.distance_squared(p)>3200.0*3200.0 {continue}
        seen.push(id);
        if let Some(mut actor)=world.query::<&mut Peer>().iter_mut(world).find(|r|r.id==id) {
            actor.goal=goal;actor.yaw=yaw;actor.moving=moving;
            continue
        }
        let Ok(mut files)=crate::npcs::model_files(&world.resource::<game::Data>().0.assets) else{continue};
        let Some(model)=files.remove(kind.preset().0) else{continue};
        let scene=models::scene(world.resource::<AssetServer>(),&model);
        world.spawn((scene,Transform::from_translation(goal).with_rotation(yaw)
            .with_scale(Vec3::splat(crate::iso::MODEL_SCALE)),models::Ordered::default(),
            Peer{id:id.to_string(),class:kind,goal,yaw,moving,animation:None}));
    }
    let gone:Vec<_>=world.query::<(Entity,&Peer)>().iter(world)
        .filter_map(|(e,peer)|(!seen.contains(&peer.id.as_str())).then_some(e)).collect();
    for e in gone {world.despawn(e);}
    if let Some(hits)=reply["hits"].as_array(){
        for a in hits.iter().take(32) {
            let Some(id)=a[0].as_u64() else{continue};
            let Some(target)=world.resource::<names::Names>().get(names::Id::Placed(id as u32)) else{continue};
            if world.get::<crate::npcs::Npc>(target).is_none(){continue}
            let Some(t)=world.get::<Transform>(target) else{continue};
            let at=Vec3::new(a[2].as_f64().unwrap_or_default() as f32,t.translation.y,a[3].as_f64().unwrap_or_default() as f32);
            if t.translation.distance(at)>400.0 {continue}
            if let Some(mut hp)=world.get_mut::<fight::Health>(target) {
                let amount=a[1].as_u64().unwrap_or_default().min(100000) as u32;
                if hp.current>amount {hp.current-=amount;}
                else if hp.current>0 {world.write_message(fight::SuddenDeath{killer:None,target});}
            }
        }
    }
}
fn animate(time:Res<Time<Real>>,mut peers:Query<(Entity,&mut Transform,&mut Peer,&models::Source)>,
    children:Query<&Children>,mut players:Query<&mut AnimationPlayer>,
    gltfs:Res<Assets<Gltf>>,mut graphs:ResMut<Assets<AnimationGraph>>,mut commands:Commands) {
    for (e,mut t,mut peer,src) in &mut peers {
        let k=(time.delta_secs()*13.0).min(1.0);
        t.translation=t.translation.lerp(peer.goal,k);
        t.rotation=t.rotation.slerp(peer.yaw,k);
        let Some(gltf)=gltfs.get(&src.0) else{continue};
        if peer.animation.is_none(){
            let [idle,_,run]=peer.class.preset().1;
            let Some(a)=gltf.named_animations.get(idle) else{continue};
            let b=gltf.named_animations.get(run).unwrap_or(a);
            let (graph,nodes)=AnimationGraph::from_clips([a.clone(),b.clone()]);
            peer.animation=Some((graphs.add(graph),nodes));
        }
        let Some((graph,nodes))=&peer.animation else{continue};
        for child in children.iter_descendants(e) {
            if let Ok(mut player)=players.get_mut(child){
                let node=nodes[usize::from(peer.moving)];
                if !player.is_playing_animation(node){
                    commands.entity(child).insert(AnimationGraphHandle(graph.clone()));
                    player.stop_all().play(node).repeat();
                }
                break
            }
        }
    }
}
