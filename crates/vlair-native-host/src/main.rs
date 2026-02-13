mod handler;
mod protocol;

use std::io::{self, Read, Write};

use vlair_core::storage;
use vlair_core::vault::Vault;

use crate::handler::Handler;
use crate::protocol::{Request, Response};

fn read_message(input: &mut impl Read) -> io::Result<Request> {
    let mut len_buf = [0u8; 4];
    input.read_exact(&mut len_buf)?;
    let len = u32::from_ne_bytes(len_buf) as usize;

    // Cap at 1MB to prevent abuse
    if len > 1_048_576 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Message too large",
        ));
    }

    let mut buf = vec![0u8; len];
    input.read_exact(&mut buf)?;
    serde_json::from_slice(&buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn write_message(output: &mut impl Write, response: &Response) -> io::Result<()> {
    let json = serde_json::to_vec(response)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let len = (json.len() as u32).to_ne_bytes();
    output.write_all(&len)?;
    output.write_all(&json)?;
    output.flush()?;
    Ok(())
}

fn main() {
    let vault_path = storage::default_vault_path();
    let vault_file = match storage::load_vault(&vault_path) {
        Ok(vf) => vf,
        Err(e) => {
            eprintln!("Failed to load vault at {:?}: {e}", vault_path);
            std::process::exit(1);
        }
    };

    let vault = Vault::from_file(vault_file.clone());
    let mut handler = Handler::new(vault, vault_file);

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut input = stdin.lock();
    let mut output = stdout.lock();

    loop {
        let request = match read_message(&mut input) {
            Ok(req) => req,
            Err(e) => {
                // stdin closed (browser disconnected) or parse error
                eprintln!("Read error: {e}");
                break;
            }
        };

        let response = handler.handle(request);

        if let Err(e) = write_message(&mut output, &response) {
            eprintln!("Write error: {e}");
            break;
        }
    }
}
