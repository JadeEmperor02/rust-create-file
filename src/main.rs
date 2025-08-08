use std::fs::{OpenOptions, File};
use std::io::{self, Write};

fn main() -> io::Result<()> {
   let file_name: &str = "my_data.txt";
   let content_to_write: &str = "\nRust is a systems programmin language that runs blazingly fast, prevents segfaults, and guarantees thread safety.";

    //    Write the content to the file
    let opened: Result<(), io::Error> =  write_to_file(file_name, content_to_write);
    match opened{
        Ok(_)=> println!("successfully written to file: {}", file_name),
        Err(e)  =>  match e.kind() {
            io::ErrorKind::PermissionDenied => println!("Permission denied: {}", e),
            _ => println!("an unknown error occurred: {}", e),
            
        }
    }

    Ok(())
}

fn write_to_file(file_name: &str, content: &str) -> io::Result<()>{
    let mut file: File = OpenOptions::new().append(true).create(true).open(file_name)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}