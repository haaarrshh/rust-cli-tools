use std::fs;

fn main() {
	//Read the current directory ("./")
	let paths = fs::read_dir("./").expect("Failed to read directory");

	println!("Content of current dirctory:");

	for path in paths {
		let entry = path.expect("Failed to read entry");
		let file_name = entry.file_name();
		let file_name_str = file_name.to_string_lossy();
		
		//check if it's a file or a directory
		let metadata = entry.metadata().expect("Failed to read metadata");
		let item_type = if metadata.is_dir() { "Dir_"} else {"file_"};

		println!("{}{}", item_type, file_name_str);
	}
}
