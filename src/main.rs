/*
 *
 */

use std::{
  io::{self, Read, Write, BufReader, BufRead},
  net::{TcpStream},
  thread,
};

use serde::{
  Deserialize,
  de::DeserializeOwned,
  Serialize,
};

use rpassword;
use colored::Colorize;

/*
 *
 */
fn recv<T: DeserializeOwned> (reader: &mut BufReader<TcpStream>) -> io::Result<T> {
  let mut line = String::new();

  let bytes = reader.read_line(&mut line)?;

  if bytes == 0 {
    return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "client disconnected"));
  }

  let value = serde_json::from_str(line.trim_end())
    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

  Ok(value)
}

/*
 *
 */
fn send<T: Serialize> (stream: &mut TcpStream, value: &T) -> io::Result<()> {
  let mut json = serde_json::to_string(value)
    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

  json.push('\n');

  stream.write_all(json.as_bytes())?;
  stream.flush()?;

  Ok(())
}

/*
 * Get the first argument or else prompt the user for a string
 */
fn get_arg_or_string(args: &[&str], prompt: &str) -> Option<String> {
  if let Some(arg) = args.get(0) {
    let trimmed = arg.trim();

    if trimmed.is_empty() {
      None
    } else {
      Some(trimmed.to_string())
    }
  } else {
    print!("{}", prompt);
    io::stdout().flush().ok()?;

    let mut input = String::new();

    if io::stdin().read_line(&mut input).is_err() {
      return None;
    }

    let trimmed = input.trim();

    if trimmed.is_empty() {
      None
    } else {
      Some(trimmed.to_string())
    }
  }
}

/*
 * Prompt the user for a password, which is inputted invisibly
 */
fn get_password(prompt: &str) -> Option<String> {
  match rpassword::prompt_password(prompt) {
    Ok(input) => {
      let trimmed = input.trim();

      if trimmed.is_empty() {
        None
      } else {
        Some(trimmed.to_string())
      }
    }
    Err(_) => None
  }
}

struct Command {
  name: &'static str,
  desc: &'static str,
  args: &'static [Argument],
}

struct Argument {
  name: &'static str,
  desc: &'static str,
  // required: bool,
}

const COMMANDS: &[Command] = &[
  Command {
    name: "help",
    desc: "Show available commands",
    args: &[],
  },
  Command {
    name: "quit",
    desc: "Quit the application",
    args: &[],
  },
];

const USER_COMMANDS: &[Command] = &[
  Command {
    name: "signup",
    desc: "Sign up new user",
    args: &[
      Argument {
        name: "name",
        desc: "Name of user signing up",
      }
    ],
  },
  Command {
    name: "login",
    desc: "Login existing user",
    args: &[
      Argument {
        name: "name",
        desc: "Name of user logging in",
      }
    ],
  },
];

const ROOM_COMMANDS: &[Command] = &[
  Command {
    name: "join",
    desc: "Join new room",
    args: &[
      Argument {
        name: "room",
        desc: "Name of room to join",
      }
    ],
  },
  Command {
    name: "leave",
    desc: "Leave room",
    args: &[],
  },
  Command {
    name: "enter",
    desc: "Enter room",
    args: &[
      Argument {
        name: "room",
        desc: "Name of room to enter",
      }
    ],
  },
  Command {
    name: "exit",
    desc: "Exit room",
    args: &[],
  },
  Command {
    name: "create",
    desc: "Create new room",
    args: &[
      Argument {
        name: "room",
        desc: "Name of room to create",
      }
    ],
  },
  Command {
    name: "delete",
    desc: "Delete room permanently",
    args: &[
      Argument {
        name: "room",
        desc: "Name of room to delete",
      }
    ],
  },
  Command {
    name: "rooms",
    desc: "List available rooms",
    args: &[],
  },
];

/*
 * Print out command (part of help command)
 */
fn print_command(command: &Command) {
  print!("{:<6}", command.name.red());

  for arg in command.args {
    print!(" <{}>", arg.name.blue());
  }

  println!("\n  {}", command.desc);

  for arg in command.args {
    println!("    {:<4} {}", arg.name.blue(), arg.desc);
  }

  println!();
}

/*
 * Handle help command:
 * - print out available commands
 */
fn handle_help(_args: &[&str]) {
  println!("Available commands:");

  for command in COMMANDS {
    print_command(command);
  }

  println!("User commands:");
  for command in USER_COMMANDS {
    print_command(command);
  }

  println!("Room commands:");
  for command in ROOM_COMMANDS {
    print_command(command);
  }
}

#[derive(Serialize)]
struct Request {
  action:  String,
  name:    Option<String>,
  message: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Response {
  action:  String,
  user:    Option<String>,
  message: Option<String>,
}

/*
 *
 */
fn handle_signup(args: &[&str]) {
  let user = match get_arg_or_string(args, "Name: ") {
    Some(user) => user,
    None => {
      println!("No user provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(password) => password,
    None => {
      println!("No password provided");
      return;
    }
  };
  
  let confirm = match get_password("Confirm: ") {
    Some(confirm) => confirm,
    None => {
      println!("No confirm provided");
      return;
    }
  };

  if password != confirm {
    println!("Different passwords inputted");
    return;
  }

  println!("Signing up ({} {})", user, password);
}

/*
 *
 */
fn handle_login(args: &[&str]) {
  let user = match get_arg_or_string(args, "Name: ") {
    Some(user) => user,
    None => {
      println!("No user provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(password) => password,
    None => {
      println!("No password provided");
      return;
    }
  };

  println!("Logging in ({} {})", user, password);
}

/*
 *
 */
fn handle_logout(_args: &[&str]) {
  println!("Logging out!");
}

/*
 *
 */
fn handle_create(args: &[&str]) {
  let room = match get_arg_or_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(password) => password,
    None => {
      println!("No password provided");
      return;
    }
  };

  let confirm = match get_password("Confirm: ") {
    Some(confirm) => confirm,
    None => {
      println!("No confirm provided");
      return;
    }
  };

  if password != confirm {
    println!("Different passwords inputted");
    return;
  }

  println!("Creating room {}", room);
}

/*
 *
 */
fn handle_delete(args: &[&str]) {
  let room = match get_arg_or_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(password) => password,
    None => {
      println!("No password provided");
      return;
    }
  };

  println!("Deleting room {}", room);
}

/*
 *
 */
fn handle_enter(args: &[&str]) {
  let room = match get_arg_or_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(password) => password,
    None => {
      println!("No password provided");
      return;
    }
  };

  println!("Entering room {}", room);
}

/*
 *
 */
fn handle_exit(_args: &[&str]) {
  println!("Exiting room");
}

/*
 *
 */
fn handle_join(args: &[&str]) {
  let room = match get_arg_or_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(password) => password,
    None => {
      println!("No password provided");
      return;
    }
  };

  println!("Joining room {}", room);
}

/*
 *
 */
fn handle_leave(args: &[&str]) {
  let room = match get_arg_or_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  println!("Leaving room {}", room);
}

/*
 *
 */
fn handle_rooms(_args: &[&str]) {
  println!("Rooms:");
}

/*
 *
 */
fn handle_quit(_args: &[&str]) {
  std::process::exit(0);
}

/*
 *
 */
fn handle_command(input: &str) {
  let parts: Vec<&str> = input[1..].split_whitespace().collect();

  if parts.is_empty() {
    println!("Empty command");
    return;
  }

  let command = parts[0];
  let args    = &parts[1..];

  match command {
    "help"   => handle_help(args),
    "rooms"  => handle_rooms(args),

    "signup" => handle_signup(args),
    "login"  => handle_login(args),
    "logout" => handle_logout(args),

    "enter"  => handle_enter(args),
    "exit"   => handle_exit(args),

    "create" => handle_create(args),
    "delete" => handle_delete(args),

    "join"   => handle_join(args),
    "leave"  => handle_leave(args),

    "quit"   => handle_quit(args),

    _ => println!("Unknown command: /{}", command),
  }
}

/*
 *
 */
fn send_message(stream: &mut TcpStream, message: &str) -> io::Result<()> {
  send(stream, &Request {
    name:   None,
    action: "message".to_string(),
    message: Some(message.to_string()),
  })?;

  Ok(())
}


/*
ChatGPT got me this idea:

impl Client {
    fn connect(addr: &str) -> std::io::Result<Self> {
        let stream = TcpStream::connect(addr)?;
        Ok(Self { stream })
    }

    fn send(&mut self, data: &[u8]) -> std::io::Result<()> {
        use std::io::Write;
        self.stream.write_all(data)
    }
}
*/

/*
 *
 */
fn run_reader(mut stream: TcpStream) -> io::Result<()> {
  let mut reader = BufReader::new(stream.try_clone()?);

  loop {
    let response: Response = recv(&mut reader)?;

    match response.action.as_str() {
      "message" => {
        let user = response.user.as_deref().unwrap_or("anonymous");

        if let Some(msg) = response.message {
          println!("[{}]: {}", user, msg);
        }
      }

      _ => println!("Unknown action: {}", response.action),
    }
  }

  Ok(())
}

/*
 *
 */
fn run_writer(mut stream: TcpStream) -> io::Result<()> {
  let stdin = io::stdin();
  let mut stdout = io::stdout();
  let mut input = String::new();

  loop {
    // print!("> ");
    // Propagate error instead of unwrap
    stdout.flush()?;

    // Reuse buffer instead of reallocating
    input.clear();

    stdin.read_line(&mut input)?;

    let input = input.trim();

    if input.is_empty() {
      continue;
    }

    if input.starts_with('/') {
      handle_command(&input);
    } else {
      send_message(&mut stream, &input);
    }
  }
}

/*
 *
 */
fn main() -> io::Result<()> {
  let name = get_arg_or_string(&[], "Name: ");

  // Try to connect to server
  match TcpStream::connect("127.0.0.1:7878") {
    Ok(mut stream) => {
      send(&mut stream, &Request {
        name:    name,
        action:  "connect".to_string(),
        message: None,
      })?;

      let reader_stream = stream.try_clone()?;

      let reader_handle = thread::spawn(move || {
        if let Err(e) = run_reader(reader_stream) {
          eprintln!("Reader error: {e}");
        }
      });

      let writer_handle = thread::spawn(move || {
        if let Err(e) = run_writer(stream) {
          eprintln!("Writer error: {e}");
        }
      });

      reader_handle.join().unwrap();
      writer_handle.join().unwrap();
    }
    Err(e) => {
      eprintln!("Failed to connect: {}", e);
    }
  }

  Ok(())
}
