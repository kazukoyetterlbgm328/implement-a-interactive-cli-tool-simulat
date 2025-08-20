use std::io;

struct CLI {
    commands: Vec<String>,
}

impl CLI {
    fn new() -> CLI {
        CLI { commands: vec![] }
    }

    fn add_command(&mut self, command: String) {
        self.commands.push(command);
    }

    fn run(&self) {
        loop {
            print!("> ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();

            let input = input.trim();

            if input == "exit" {
                break;
            }

            if let Some(command) = self.commands.iter().find(|&&cmd| input == cmd) {
                println!("You ran the command: {}", command);
            } else {
                println!("Unknown command: {}", input);
            }
        }
    }
}

fn main() {
    let mut cli = CLI::new();

    cli.add_command("hello".to_string());
    cli.add_command("world".to_string());

    cli.run();
}