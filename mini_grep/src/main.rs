use std::env;
use std::fs;

fn main() { 
	//Collect comand line argument into a vector
	let args: Vec<String> = env::args().collect();

	// Ensure we have exactly 3 arguents: the program name, the query, and the file
	if args.len() < 3 {
		eprintln!("Usage: mini_grep <search_term> <file_path>");
		std::process::exit(1);
	}
	let query = &args[1];
	let file_path = &args[2];

	//Read the file content as a string
	let content = fs::read_to_string(file_path)
		.expect("Should have been able to read file");
	
	//Loop through each line and print if it contains the query
	for line in content.lines() {
		if line.contains(query) {
			println!("{}",line);
		}
	}
}
		


