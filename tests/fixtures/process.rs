//! Alleen voor tests. Dit programma wordt in een tijdelijke map gebouwd.
use std::{
    env, fs,
    io::{Write, stdout},
    path::Path,
    process::{self, Command},
    thread::sleep,
    time::Duration,
};

const INFO: &str = r#"{"title":"Test","formats":[
  {"format_id":"beeld","vcodec":"h264","acodec":"none","width":640,"height":360},
  {"format_id":"geluid","vcodec":"none","acodec":"aac"}]}"#;
const VIDEO: &str = r#"{"format":{"format_name":"mp4"},"streams":[
  {"codec_type":"video","index":0,"codec_name":"h264","width":640,"height":360}]}"#;
const AUDIO: &str = r#"{"format":{"format_name":"mp4"},"streams":[
  {"codec_type":"audio","index":0,"codec_name":"aac","channels":2}]}"#;
const DONE: &str = r#"DL:{"status":"finished","downloaded_bytes":10,"total_bytes":10}"#;

fn block(leave_child: bool) -> ! {
    let child = Command::new(env::current_exe().unwrap())
        .arg("fixture-child")
        .spawn()
        .unwrap();
    fs::write("parent.pid", process::id().to_string()).unwrap();
    fs::write("child.pid", child.id().to_string()).unwrap();
    // Test de situatie waarin het bovenliggende proces uit zichzelf stopt.
    // Het kind houdt de beide uitvoerpijpen nog open.
    if leave_child {
        while !Path::new("ready").exists() {
            sleep(Duration::from_millis(5));
        }
        process::exit(33);
    }
    sleep(Duration::from_secs(12));
    process::exit(12);
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "fixture-child") {
        fs::write("ready", b"").unwrap();
        sleep(Duration::from_secs(12));
        return;
    }
    let case = fs::read_to_string("scenario").unwrap();
    match case.as_str() {
        "timeout" => block(false),
        "orphan" => block(true),
        "flood" => {
            for _ in 0..400 {
                eprintln!("{}", "F".repeat(4096));
                println!("{}", "D".repeat(4096));
            }
            return;
        }
        _ => {}
    }
    let exe = env::current_exe().unwrap();
    match exe.file_stem().unwrap().to_str().unwrap() {
        "ffprobe" => {
            fs::write("probe.called", b"").unwrap();
            if case == "bad-probe" {
                println!("{{onleesbaar");
            } else if args.last().unwrap().starts_with("bron0.") {
                println!("{VIDEO}");
            } else {
                println!("{AUDIO}");
            }
        }
        "ffmpeg" => {
            fs::write("merge.called", b"").unwrap();
            if case == "merge" {
                block(false);
            }
            process::exit(40);
        }
        "yt-dlp" => {
            assert_eq!(args[args.len() - 2], "--");
            assert_eq!(
                args.last().unwrap(),
                "https://example.invalid/test?a=1&sig=TESTTOKEN#fragment"
            );
            if args.iter().any(|a| a == "--dump-single-json") {
                match case.as_str() {
                    "metadata" => block(false),
                    "bad-info" => println!("{{ongeldig"),
                    _ => println!("{INFO}"),
                }
                return;
            }
            if case == "transfer" {
                block(false);
            }
            let template =
                args.windows(2).find(|a| a[0] == "-o").unwrap()[1].replace("%(ext)s", "mp4");
            let mut file = env::current_dir().unwrap().join(template);
            match case.as_str() {
                "outside" => file = file.parent().unwrap().parent().unwrap().join("bron0.mp4"),
                "empty" => fs::write(&file, b"").unwrap(),
                "executable" => fs::write(&file, b"MZonverwacht").unwrap(),
                _ => fs::write(&file, b"teststream").unwrap(),
            }
            println!("DL:{{");
            println!("{DONE}");
            println!("FILE:{:?}", file.to_str().unwrap());
            stdout().flush().unwrap();
            let message = match case.as_str() {
                "exit-after-100" => "Unknown failure",
                "diskfull" => "WinError 112",
                "denied" => "Permission denied",
                _ => return,
            };
            eprintln!("{message}: {}", args.last().unwrap());
            process::exit(37);
        }
        _ => process::exit(3),
    }
}
