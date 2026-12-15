#![forbid(unsafe_code)]
//! SigmaOS-data-processing — persistent task store CLI.
//!
//! Commands:
//!   add <id> <name> <status>
//!   list
//!   remove <id>
//!   stats
//!
//! State: `--file PATH`, `$SIGMAOS_DATA_PROCESSING_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/data-processing.json`.

use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_data_processing::{DataProcessing, ProcessingTask};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-data-processing: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-data-processing [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 add <id> <name> <status>\n\
         \x20 list\n\
         \x20 remove <id>\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn state_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_DATA_PROCESSING_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/data-processing.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/data-processing.json"))
        })
        .unwrap_or_else(|| PathBuf::from("data-processing.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match state_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some((cmd, cmd_args)) = rest.split_first() else {
        usage();
    };
    let mut mgr = match DataProcessing::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let mut dirty = false;

    let code = match cmd.as_str() {
        "add" => {
            let (Some(id), Some(name), Some(status)) =
                (cmd_args.first(), cmd_args.get(1), cmd_args.get(2))
            else {
                return fail("usage: add <id> <name> <status>");
            };
            let item = ProcessingTask {
                id: id.clone(),
                name: name.clone(),
                status: status.clone(),
            };
            if let Err(e) = mgr.add_task(item) {
                return fail(e);
            }
            dirty = true;
            ExitCode::SUCCESS
        }
        "list" => {
            for it in mgr.items() {
                println!("{}	{}	{}", it.id, it.name, it.status);
            }
            ExitCode::SUCCESS
        }
        "remove" => match cmd_args.first() {
            Some(id) => {
                if mgr.remove(id).is_some() {
                    dirty = true;
                    ExitCode::SUCCESS
                } else {
                    fail(format!("no such task: {id}"))
                }
            }
            None => fail("remove requires an id"),
        },
        "stats" => {
            println!("tasks: {}", mgr.task_count());
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    code
}
