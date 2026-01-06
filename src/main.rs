use discord_rich_presence::activity::Activity;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use signal_hook::{
    consts::{SIGHUP, SIGINT, SIGTERM},
    iterator::Signals,
};
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::Path,
    process, thread,
    time::Duration,
};

fn cleanup_and_exit(pid_file: &str) -> ! {
    let _ = fs::remove_file(pid_file);
    println!("程式結束，刪除 PID file");
    process::exit(0);
}

fn main() {
    let pid_file_path = "/tmp/ghostty_presence.pid";

    // 單例檢查
    if Path::new(pid_file_path).exists() {
        println!("Discord RPC 已經在運行，退出...");
        return;
    }

    // 建立 PID file
    if let Ok(mut f) = File::create(pid_file_path) {
        let _ = write!(f, "{}", process::id());
    }

    // === 設定 signal handler（Cmd+Q、kill、關閉 terminal）===
    let pid_file = pid_file_path.to_string();
    let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP]).expect("無法註冊 signal handler");

    thread::spawn(move || {
        for _ in signals.forever() {
            cleanup_and_exit(&pid_file);
        }
    });

    let app_id = env::var("DCPRESENCE_APP_ID").expect("請先設定 DCPRESENCE_APP_ID 環境變數");
    let mut client = DiscordIpcClient::new(&app_id);

    if let Err(e) = client.connect() {
        eprintln!("無法連上 Discord IPC: {:?}", e);
        cleanup_and_exit(pid_file_path);
    }

    println!("已成功連上 Discord Rich Presence");

    loop {
        let act = Activity::new()
            .details("Terminal")
            .state("一個決定誰是0誰是1的遊戲");

        if let Err(err) = client.set_activity(act) {
            eprintln!("Discord RPC error: {:?}", err);
            loop {
                thread::sleep(Duration::from_secs(120));
                if client.connect().is_ok() {
                    break;
                }
            }
        }

        thread::sleep(Duration::from_secs(1200));
    }
}
