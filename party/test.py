"""Two independent OpenNet clients. pip install websockets"""
from websockets.sync.client import connect
import json,sys
url=sys.argv[1] if len(sys.argv)>1 else "wss://lobby.rgc.zone/sacred-v1"
def client():return connect(url,origin="http://127.0.0.1:8765",open_timeout=12)
def recv(p,match):
 for _ in range(30):
  item=json.loads(p.recv(timeout=6))
  if match(item):return item
 raise AssertionError('event missing')
def send(p,**kw):p.send(json.dumps(kw))
with client() as a,client() as b:
 hero={'name':'Vera','class':'Vampiress'}
 send(a,create=True,title='Ancaria test',max=2,**hero,**{'pass':'night'})
 r=recv(a,lambda m:m.get('room'))['room']
 assert 'pass' not in r
 recv(b,lambda m:r in m.get('rooms',[]))
 send(b,join=r['id'],**hero)
 assert recv(b,lambda m:'error'in m)['error']=='password'
 send(b,join=r['id'],**hero,**{'pass':'night'})
 recv(a,lambda m:len(m.get('players',[]))==2 and m['room'])
 send(a,start=True)
 assert recv(a,lambda m:'error'in m)['error']=='ready'
 send(b,ready=True)
 recv(a,lambda m:all(p['ready'] for p in m['players']))
 send(a,start=True)
 for p in (a,b):recv(p,lambda m:m.get('room') and m['room']['started'])
 for k,v in [('pos',[23,3,0,0,True,6,10,1]),('hit',[3,2,1,5]),('chat','Привет')]:
  send(b,**{k:v})
  recv(a,lambda m:m.get(k)==v)
 send(a,leave=True)
 recv(b,lambda m:m.get('ended'))
 print('OK discovery, password, ready, start, position, damage, chat, close')
