use clap::Parser;
use commands::{Command, CommandRunner, PluginSubcommand, SwcCliOptions};

mod commands;
mod util;
mod worker;

pub fn run() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().map(std::ffi::OsString::as_os_str)
        == Some(std::ffi::OsStr::new("--persistent_worker"))
    {
        return worker::run();
    }
    if args
        == [
            std::ffi::OsString::from("--clone-private-inline"),
            std::ffi::OsString::from("--persistent_worker"),
        ]
    {
        return worker::run_inline();
    }
    let command = SwcCliOptions::parse().command;

    match &command {
        Command::Plugin(PluginSubcommand::New(options)) => options.execute(),
        Command::Compile(options) => options.execute(),
        Command::Minify(options) => options.execute(),
        Command::Bundle(options) => options.execute(),
        Command::Lint(options) => options.execute(),
    }
}
