use std::{
  io::{self, BufReader, BufRead, Read, Write},
  net::{TcpListener, TcpStream},
  collections::{HashMap},
};
use rpassword;

#[derive(Debug)]
struct HttpRequest {
  method: String,
  path: String,
  version: String,
  headers: HashMap<String, String>,
  body: String,
}

#[derive(Debug)]
struct HttpResponse {
  version: String,
  status: u16,
  reason: String,
  headers: HashMap<String, String>,
  body: String,
}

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

fn parse_http_response(reader: &mut BufReader<TcpStream>) -> std::io::Result<HttpResponse> {
  // Read status line
  let mut status_line = String::new();
  reader.read_line(&mut status_line)?;

  let mut parts = status_line.trim().splitn(3, ' ');
  let version = parts.next().unwrap_or("").to_string();
  let status = parts.next().unwrap_or("0").parse::<u16>().unwrap_or(0);
  let reason = parts.next().unwrap_or("").to_string();

  // Read headers
  let mut headers = HashMap::new();
  let mut line = String::new();
  loop {
    line.clear();
    reader.read_line(&mut line)?;
    if line == "\r\n" {
      break;
    }
    if let Some((key, value)) = line.trim_end().split_once(":") {
      headers.insert(key.trim().to_string(), value.trim().to_string());
    }
  }

  // Read body if Content-Length is set
  let mut body = String::new();
  if let Some(cl) = headers.get("Content-Length") {
    if let Ok(len) = cl.parse::<usize>() {
      let mut buf = vec![0; len];
      reader.read_exact(&mut buf)?;
      body = String::from_utf8_lossy(&buf).to_string();
    }
  }

  Ok(HttpResponse {
    version,
    status,
    reason,
    headers,
    body,
  })
}

fn parse_http_request(reader: &mut BufReader<TcpStream>) -> Result<Option<HttpRequest>, std::io::Error> {
  let mut request_line = String::new();
  let bytes_read = reader.read_line(&mut request_line)?;

  if bytes_read == 0 {
    // Connection closed
    return Ok(None);
  }

  let mut parts = request_line.trim().split_whitespace();
  let method = parts.next().unwrap_or("").to_string();
  let path = parts.next().unwrap_or("").to_string();
  let version = parts.next().unwrap_or("").to_string();

  let mut headers = HashMap::new();
  let mut line = String::new();

  // Read headers
  loop {
    line.clear();
    reader.read_line(&mut line)?;
    let line_trimmed = line.trim();
    if line_trimmed.is_empty() {
      break; // End of headers
    }
    if let Some((key, value)) = line_trimmed.split_once(":") {
      headers.insert(
        key.trim().to_string(),
        value.trim().to_string(),
      );
    }
  }

  let mut body = String::new();
  if let Some(content_length) = headers.get("Content-Length") {
    if let Ok(len) = content_length.parse::<usize>() {
      let mut buf = vec![0; len];
      reader.read_exact(&mut buf)?;
      body = String::from_utf8_lossy(&buf).to_string();
    }
  }

  Ok(Some(HttpRequest {
    method,
    path,
    version,
    headers,
    body,
  }))
}

fn create_request(method: &str, path: &str, body: &str) {
  format!(
    "{} {} HTTP/1.1\r\n\
      Content-Length: {}\r\n\
      Content-Type: application/x-www-form-urlencoded\r\n\
      \r\n\
      {}",
    method,
    path,
    body.len(),
    body
  )
}

fn main() {
  let body = "username=alice&password=secret";

  let request = create_request("POST", "/users", body);

  match TcpStream::connect("127.0.0.1:7878") {
    Ok(mut stream) => {
      stream.write_all(request.as_bytes()).expect("Failed to send request");

      let mut reader = BufReader::new(stream.try_clone().unwrap());

      match parse_http_response(&mut reader) {
        Ok(response) => {
          println!("--- Parsed Request ---");
          println!("Version: {}", response.version);
          println!("Status: {}", response.status);
          println!("Reason: {}", response.reason);
          println!("Headers:");
          for (k, v) in &response.headers {
            println!("  {}: {}", k, v);
          }
          println!("Body:\n{}", response.body);
          println!("----------------------");
        }
        Err(e) => {
          return;
        }
      }
    }
    Err(e) => {
      eprintln!("Failed to connect: {}", e);
    }
  }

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
