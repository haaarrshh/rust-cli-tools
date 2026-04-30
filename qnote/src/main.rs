use std::env;
use std::fs::OpenOptions;
use std::io::Write;

fn main() {
	let args: Vec<String> = env::args().collect();
	
	if args.len() < 2 {
		eprintln!("Usage: qnote \"Your note here\"");
		std::process::exit(1);
	}
	let note = &args[1];
	let file_path = "notes.txt";

	//Open the file in append mode, create it if it doesn't exist
	let mut file = OpenOptions::new()
		.create(true)
		.append(true)
		.open(file_path)
		.expect("Fail to open or create notes.txt");

	writeln!(file, "- {}", note).expect("Failed to write to File");

	println!("Note saved!");
}
