use chrono::{Datelike, Timelike};
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};
use std::io;

mod constants;
mod lunar;

use lunar::LunarDate;

#[derive(Parser, Debug)]
#[command(name = "ccal")]
#[command(about = "显示农历日期", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// 公历年份 (不指定则使用今天)
    #[arg(short, long)]
    year: Option<u16>,

    /// 公历月份 (不指定则使用今天)
    #[arg(short, long)]
    month: Option<u8>,

    /// 公历日期 (不指定则使用今天)
    #[arg(short, long)]
    day: Option<u8>,

    /// 显示详细信息 (包含时分秒)
    #[arg(long)]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 生成 shell 补全脚本
    Completions {
        /// Shell 类型 (bash, elvish, fish, powershell, zsh)
        #[arg(short, long)]
        shell: Shell,
    },
}

fn main() {
    let cli = Cli::parse();

    // 处理子命令
    if let Some(Commands::Completions { shell }) = cli.command {
        generate_completions(shell);
        return;
    }

    let now = chrono::Local::now();

    let (year, month, day, hour, minute, second) =
        if cli.year.is_some() || cli.month.is_some() || cli.day.is_some() {
            // 用户指定了日期
            (
                cli.year.unwrap_or_else(|| now.year() as u16),
                cli.month.unwrap_or_else(|| now.month() as u8),
                cli.day.unwrap_or_else(|| now.day() as u8),
                0,
                0,
                0,
            )
        } else {
            // 使用今天（包含时分秒）
            (
                now.year() as u16,
                now.month() as u8,
                now.day() as u8,
                now.hour() as u8,
                now.minute() as u8,
                now.second() as u8,
            )
        };

    let lunar = if cli.verbose && cli.year.is_none() && cli.month.is_none() && cli.day.is_none() {
        // 详细模式且使用当前时间
        LunarDate::from_western_datetime(year, month, day, hour, minute, second)
    } else {
        LunarDate::from_western_date(year, month, day)
    };

    let lunar = lunar.expect("日期超出支持范围 (1900-2100 年)");

    println!("公历 {}年{}月{}日", year, month, day);
    if cli.verbose {
        println!("农历{}", lunar.format_verbose());
    } else {
        println!("农历{}", lunar.format());
    }
}

/// 生成 shell 补全脚本
fn generate_completions(shell: Shell) {
    let mut cmd = Cli::command();
    let name = cmd.get_name().to_string();
    generate(shell, &mut cmd, name, &mut io::stdout());
}
