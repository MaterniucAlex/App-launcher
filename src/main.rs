use std::fs;
use std::io::{Write, stdin, stdout};
use std::process::Command;

struct Application {
    name: String,
    exec: String,
    args: String,
}

fn get_apps() -> Vec<Application> {
    let mut apps: Vec<Application> = vec![];
    let paths = [
        "/home/Alex/.local/share/applications/",
        "/usr/share/applications/",
        "/usr/local/share/applications/",
    ];
    for path in paths {
        if let Ok(files) = fs::read_dir(path) {
            for file in files.flatten() {
                let file_name = file.file_name().into_string().unwrap_or("".to_string());
                if !file_name.ends_with(".desktop") {
                    continue;
                }
                let mut app: Application = Application {
                    name: "".to_string(),
                    exec: "".to_string(),
                    args: "".to_string(),
                };
                let content =
                    fs::read_to_string(path.to_owned() + &file_name).unwrap_or("".to_string());
                for line in content.lines() {
                    if line.starts_with("Name") {
                        app.name = line[line.find('=').unwrap_or(line.len() - 1) + 1..line.len()]
                            .to_string();
                    }
                    if line.starts_with("Exec") {
                        let exec_start = line.find('=').unwrap_or(line.len() - 1) + 1;
                        let arg_start = line
                            .get(exec_start..)
                            .expect("")
                            .find(' ')
                            .unwrap_or(line.len() - exec_start)
                            + exec_start;
                        app.exec = line[exec_start..arg_start].to_string();
                        app.args = line[arg_start..line.len()].trim().to_string();
                    }
                }
                apps.push(app);
            }
        }
    }
    apps
}

fn main() {
    let apps = get_apps();

    for (count, app) in (1..).zip(apps.iter()) {
        println!("{count}) {}", app.name);
    }

    print!("> ");
    let _ = stdout().flush();
    let mut input: String = String::new();
    stdin().read_line(&mut input).expect("cv");
    let input = input.trim_end().parse::<usize>().unwrap_or(0);

    let app = &apps[input - 1];
    //println!("{}", app.name);
    //println!("{} : {}", app.exec, app.args);
    //println!("{}", app.args);
    let _output = Command::new(app.exec.clone())
        .arg(app.args.clone())
        .output()
        .expect("command failed to run");
}
