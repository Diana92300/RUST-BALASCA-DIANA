use std::fs;

enum Command {
    Ping,
    Count,
    Times { count: usize },
    Stop,
    ShowFile,
}

impl Command {
    fn get_name(&self) -> &'static str {
        match self {
            Command::Ping => "ping",
            Command::Count => "count",
            Command::Times { .. } => "times",
            Command::Stop => "stop",
            Command::ShowFile => "show_file",
        }
    }

    fn exec(&mut self, args: Vec<String>) -> Result<(), String> {
        match self {
            Command::Ping => {
                println!("pong!");
                Ok(())
            }
            Command::Count => {
                println!("counted {} args", args.len());
                Ok(())
            }
            Command::Times { count } => {
                *count += 1;
                println!("called {} times", *count);
                Ok(())
            }
            Command::Stop => {
                println!("Stopping execution.");
                std::process::exit(0);
            }
            Command::ShowFile => {
                if args.len() != 1 {
                    return Err("Usage: show_file <file_path>".to_string());
                }

                let file_path = &args[0];

                match fs::read_to_string(file_path) {
                    Ok(contents) => {
                        let lines: Vec<&str> = contents.lines().collect();

                        for line in lines {
                            println!("{}", line);
                            println!("----------");
                        }

                        Ok(())
                    }
                    Err(_) => Err(format!("Error reading file: {}", file_path)),
                }
            }
        }
    }
}

struct CommandManager {
    commands: Vec<Command>,
}

impl CommandManager {
    fn new() -> Self {
        CommandManager {
            commands: Vec::new(),
        }
    }

    fn register_command(&mut self, command: Command) {
        self.commands.push(command);
    }

    fn run(&mut self, file_path: &str) {
        if let Ok(commands) = fs::read_to_string(file_path) {
            for line in commands.lines() {
                let mut parts = line.split_whitespace();
                if let Some(command_name) = parts.next() {
                    let args: Vec<String> = parts.map(String::from).collect();
                    self.execute_command(command_name.trim(), args);
                }
            }
        } else {
            println!("Error reading file.");
        }
    }

    fn execute_command(&mut self, command_name: &str, args: Vec<String>) {
        if let Some(command) = self
            .commands
            .iter_mut()
            .find(|cmd| cmd.get_name() == command_name)
        {
            if let Err(err) = command.exec(args) {
                println!("Error executing command '{}': {}", command_name, err);
            }
        } else {
            println!("Unknown command: {}", command_name);
        }
    }
}

fn main() {
    let mut command_manager = CommandManager::new();

    command_manager.register_command(Command::Ping);
    command_manager.register_command(Command::Count);
    command_manager.register_command(Command::Times { count: 0 });
    command_manager.register_command(Command::ShowFile);
    command_manager.register_command(Command::Stop);

    command_manager.run("src/input.txt");
}
