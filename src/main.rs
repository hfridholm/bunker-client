use std::io::{self, Write};
use rpassword;

fn get_string(args: &[&str], prompt: &str) -> Option<String> {
  if let Some(room) = args.get(0) {
    let trimmed = room.trim();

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

fn handle_help(_args: &[&str]) {
  println!("Available commands:");
}

fn handle_signup(args: &[&str]) {
  let user = match get_string(args, "Name: ") {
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
    Some(pw) => pw,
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

fn handle_login(args: &[&str]) {
  let user = match get_string(args, "Name: ") {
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

fn handle_logout(_args: &[&str]) {
  println!("Logging out!");
}

fn handle_create(args: &[&str]) {
  let room = match get_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(pw) => pw,
    None => {
      println!("No password provided");
      return;
    }
  };

  let confirm = match get_password("Confirm: ") {
    Some(pw) => pw,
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

fn handle_delete(args: &[&str]) {
  let room = match get_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(pw) => pw,
    None => {
      println!("No password provided");
      return;
    }
  };

  println!("Deleting room {}", room);
}

fn handle_enter(args: &[&str]) {
  let room = match get_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(pw) => pw,
    None => {
      println!("No password provided");
      return;
    }
  };

  println!("Entering room {}", room);
}

fn handle_exit(_args: &[&str]) {
  println!("Exiting room");
}

fn handle_join(args: &[&str]) {
  let room = match get_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  let password = match get_password("Password: ") {
    Some(pw) => pw,
    None => {
      println!("No password provided");
      return;
    }
  };

  println!("Joining room {}", room);
}

fn handle_leave(args: &[&str]) {
  let room = match get_string(args, "Room: ") {
    Some(room) => room,
    None => {
      println!("No room provided");
      return;
    }
  };

  println!("Leaving room {}", room);
}

fn handle_rooms(_args: &[&str]) {
  println!("Rooms:");
}

fn handle_quit(_args: &[&str]) {
  std::process::exit(0);
}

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

fn send_message(input: &str) {
  let message = input;

  println!("Sending message: {}", message);
}

fn main() {
  loop {
    print!("> ");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    if let Err(err) = io::stdin().read_line(&mut input) {
      println!("Error reading input: {}", err);
      continue;
    }

    let input = input.trim();

    if input.is_empty() {
      continue;
    }

    if input.starts_with('/') {
      handle_command(&input);
    } else {
      send_message(&input);
    }
  }
}
