//! The reference of the game's command line, commands and keys, `docs/12-game-reference.md`, made
//! from their registries ([`crate::Cli`], [`command::registry`], [`Action`]) and kept current by
//! [`the_reference_is_current`], as `opensacred-docs` keeps the code map: `UPDATE_GAME_REFERENCE=1`
//! writes it again (docs/10 §6, §9).

use std::fmt::Write as _;

use clap::{Arg, Command, CommandFactory};

use crate::command;
use crate::controls::Action;

/// The reference, from the workspace's root.
const FILE: &str = "docs/12-game-reference.md";

/// The variable whose presence writes the reference again.
const UPDATE: &str = "UPDATE_GAME_REFERENCE";

/// The reference, as the registries give it.
fn reference() -> String {
    let mut out = String::new();
    out.push_str("# The game's command line, commands and keys\n\n");
    let _ = writeln!(
        out,
        "Generated from the code's registries by the test `reference::the_reference_is_current` \
         of `opensacred-game`; `{UPDATE}=1 cargo nextest run -p opensacred-game -E \
         'test(reference)'` writes it again, and nothing else does."
    );
    out.push_str(
        "What no registry holds, why and how the parts fit, is in `docs/10-game-tools.md`.\n\n",
    );

    let mut cli = crate::Cli::command();
    cli.build();
    out.push_str("## 1. The command line\n\n");
    out.push_str("`opensacred-game [OPTIONS]`, its options:\n\n");
    out.push_str("| Option | What it does |\n|---|---|\n");
    for arg in shown(&cli) {
        row(&mut out, &[&format!("`{}`", option(arg)), &described(arg)]);
    }

    let mut commands = command::registry();
    commands.build();
    out.push_str("\n## 2. The commands\n\n");
    out.push_str(
        "A command runs from the console, `--exec`, `--script`, the command `exec` and remote \
         control alike (docs/10 §6); `help [COMMAND]` prints its help in the game.\n\n",
    );
    out.push_str("| Command | What it does |\n|---|---|\n");
    let given: Vec<&str> = shown(&cli).filter_map(Arg::get_long).collect();
    for command in commands.get_subcommands() {
        rows(&mut out, command, "", &given);
    }

    out.push_str("\n## 3. The keys\n\n");
    out.push_str(
        "The defaults of `controls.toml`, each action under its section, its keys named by their \
         place on a US layout (docs/10 §9).\n\n",
    );
    out.push_str("| Section | Action | Keys | What it does |\n|---|---|---|---|\n");
    for action in Action::all() {
        let keys: Vec<String> = action
            .default_keys()
            .iter()
            .map(|key| format!("`{key}`"))
            .collect();
        row(
            &mut out,
            &[
                &format!("`[{}]`", action.section().name()),
                &format!("`{}`", action.name()),
                &keys.join(", "),
                action.does(),
            ],
        );
    }
    out
}

/// A command's row, then its subcommands', each named after `parent`; `new-game`'s options that
/// the command line has too (`given`) are named alone, as §1 tells them (#5809).
fn rows(out: &mut String, command: &Command, parent: &str, given: &[&str]) {
    if command.is_hide_set() {
        return;
    }
    if command.get_name() == "help" {
        let about = text(command.get_about());
        row(out, &[&format!("`{parent}help [COMMAND]`"), &about]);
        return;
    }
    let name = format!("{parent}{}", command.get_name());
    let mut usage = name.clone();
    for arg in command.get_positionals().filter(|arg| !arg.is_hide_set()) {
        usage.push(' ');
        usage.push_str(&positional(arg));
    }
    let subcommands: Vec<&Command> = command
        .get_subcommands()
        .filter(|sub| !sub.is_hide_set() && sub.get_name() != "help")
        .collect();
    if !subcommands.is_empty() {
        // An action that may be left out leaves the command to do its own.
        let required = command.is_subcommand_required_set();
        usage.push_str(if required { " ACTION" } else { " [ACTION]" });
    }
    let mut what = text(command.get_long_about().or(command.get_about()));
    let (shared, own): (Vec<&Arg>, Vec<&Arg>) = shown(command).partition(|arg| {
        name == "new-game" && arg.get_long().is_some_and(|long| given.contains(&long))
    });
    let mut arguments: Vec<String> = own
        .into_iter()
        .map(|arg| {
            let name = if arg.is_positional() {
                positional(arg)
            } else {
                option(arg)
            };
            let help = described(arg);
            if help.is_empty() {
                format!("`{name}`")
            } else {
                format!("`{name}`: {help}")
            }
        })
        .collect();
    if !shared.is_empty() {
        let names: Vec<String> = shared
            .iter()
            .map(|arg| format!("`{}`", option(arg)))
            .collect();
        arguments.push(format!("the command line's {}, §1", names.join(", ")));
    }
    if !arguments.is_empty() {
        let _ = write!(what, " ({})", arguments.join("; "));
    }
    row(out, &[&format!("`{usage}`"), &what]);
    let parent = format!("{name} ");
    for sub in subcommands {
        rows(out, sub, &parent, given);
    }
}

/// The arguments worth a word: every option but help and version, and the positionals that have
/// help of their own.
fn shown(command: &Command) -> impl Iterator<Item = &Arg> {
    command.get_arguments().filter(|arg| {
        let id = arg.get_id().as_str();
        !arg.is_hide_set()
            && id != "help"
            && id != "version"
            && (!arg.is_positional() || arg.get_help().is_some())
    })
}

/// A positional argument as a usage names it: `NAME`, `[NAME]`, `NAME…`, or its values `a|b`.
fn positional(arg: &Arg) -> String {
    let values = values(arg);
    let name = if values.is_empty() {
        value_name(arg)
    } else {
        values.join("|")
    };
    let many = arg
        .get_num_args()
        .is_some_and(|range| range.max_values() > 1);
    let name = if many { format!("{name}…") } else { name };
    if arg.is_required_set() {
        name
    } else {
        format!("[{name}]")
    }
}

/// An option as a usage names it: `--long`, `--long VALUE`, or `--long [VALUE]` where its value
/// may be left out.
fn option(arg: &Arg) -> String {
    let long = arg.get_long().map_or_else(
        || format!("-{}", arg.get_short().unwrap_or('?')),
        |long| format!("--{long}"),
    );
    if !arg.get_action().takes_values() {
        return long;
    }
    let values = values(arg);
    let value = if values.is_empty() {
        value_name(arg)
    } else {
        values.join("|")
    };
    if arg
        .get_num_args()
        .is_some_and(|range| range.min_values() == 0)
    {
        format!("{long} [{value}]")
    } else {
        format!("{long} {value}")
    }
}

/// The argument's value's name, its id in capitals where it names none.
fn value_name(arg: &Arg) -> String {
    arg.get_value_names()
        .map(|names| {
            names
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_else(|| arg.get_id().as_str().to_uppercase())
}

/// The values the argument takes, where it takes a list of them.
fn values(arg: &Arg) -> Vec<String> {
    arg.get_possible_values()
        .iter()
        .filter(|value| !value.is_hide_set())
        .map(|value| value.get_name().to_owned())
        .collect()
}

/// The argument's help, then its default.
fn described(arg: &Arg) -> String {
    let mut help = text(arg.get_long_help().or(arg.get_help()));
    let defaults: Vec<String> = arg
        .get_default_values()
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    if arg.get_action().takes_values() && !defaults.is_empty() {
        let default = format!("{} by default", defaults.join(" "));
        if help.is_empty() {
            help = default;
        } else {
            let _ = write!(help, "; {default}");
        }
    }
    help
}

/// A help's text on one line, its style dropped, each paragraph but the last ended by a full stop.
fn text(help: Option<&clap::builder::StyledStr>) -> String {
    let help = help.map(ToString::to_string).unwrap_or_default();
    let paragraphs: Vec<String> = help
        .split(
            "

",
        )
        .map(|paragraph| paragraph.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|paragraph| !paragraph.is_empty())
        .collect();
    let count = paragraphs.len();
    paragraphs
        .into_iter()
        .enumerate()
        .map(|(number, paragraph)| {
            let ended = paragraph.ends_with(['.', ';', ':', '!', '?']);
            if number + 1 < count && !ended {
                format!("{paragraph}.")
            } else {
                paragraph
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A table's row of these cells, a `|` in one escaped.
fn row(out: &mut String, cells: &[&str]) {
    out.push('|');
    for cell in cells {
        let _ = write!(out, " {} |", cell.replace('|', "\\|"));
    }
    out.push('\n');
}

/// The reference is what the registries give; with [`UPDATE`] set, it is written again.
#[test]
fn the_reference_is_current() -> anyhow::Result<()> {
    let path = opensacred_locate::checkout().join(FILE);
    let wanted = reference();
    if std::env::var_os(UPDATE).is_some() {
        std::fs::write(&path, &wanted)?;
        return Ok(());
    }
    let found = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        found == wanted,
        "{FILE} is not what the registries give: {UPDATE}=1 cargo nextest run -p opensacred-game \
         -E 'test(reference)' writes it again"
    );
    Ok(())
}

#[test]
fn stage_frames_options_carry_their_own_help_and_not_the_command_lines() {
    let generated = reference();
    for prefix in ["| `stage sheet FILE` |", "| `stage poses` |"] {
        let row = generated
            .lines()
            .find(|line| line.starts_with(prefix))
            .unwrap_or_else(|| panic!("missing row starting with {prefix}"));
        assert!(row.contains("`--frames"), "{row}");
        assert!(!row.contains("the command line's"), "{row}");
    }
    let new_game = generated
        .lines()
        .find(|line| line.starts_with("| `new-game` |"))
        .expect("missing new-game row");
    assert!(new_game.contains("the command line's"), "{new_game}");
}
