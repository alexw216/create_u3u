use std::fs::File;
use std::io::{self, BufRead, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    // Define the path to the input file containing m3u8 links
    let input_path = Path::new("url");

    // Define the path to the output playlist file
    let output_path = Path::new("playlist.m3u");

    // Open the input file
    let input_file = File::open(&input_path)?;

    // Create a buffered reader for the input file
    let reader = io::BufReader::new(input_file);

    // Open the output file for writing
    let mut output_file = File::create(&output_path)?;

    // Write the M3U header to the output file
    writeln!(output_file, "#EXTM3U")?;

    // Iterate over each line in the input file
    for line in reader.lines() {
        let link = line?;
        println!("Processing link: {}", link);

        // Write the m3u8 link to the output playlist file
        writeln!(output_file, "#EXTINF:-1,Stream\n{}", link)?;
    }

    println!("Playlist saved as playlist.m3u");

    Ok(())
}

