use std::fs;
use std::io::{BufReader, Read, Write};
use std::time;
use rodio::{Decoder, OutputStream, Sink};
use metadata::media_file::MediaFileMetadata;
use std::path::Path;
use std::time::Duration;
use std::env::args;
use serde_json;
use directories::ProjectDirs;
use serde_json::Value;
use hyphenation::{Standard, Language, Hyphenator, Iter};

fn main() {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();

    let (source_path, lyrics_path, song_name) = match args().collect::<Vec<String>>().contains(&"default".to_string()) {
        true => {
            let source_path: &Path = Path::new("/Users/mads/RustroverProjects/Karaoke_Machine/src/assets/test.mp3");
            let lyrics_path: &Path = Path::new("/Users/mads/RustroverProjects/Karaoke_Machine/src/assets/lyrics.txt");
            let song_name:String = String::from("McDonalds at the pentagon");
            (source_path.to_owned(), lyrics_path.to_owned(), song_name.to_owned())
        },
        false => {
            // Get filepaths
            print!("Enter the audio file's path: ");
            std::io::stdout().flush().unwrap();
            let mut source_path = String::new();
            let _ = std::io::stdin().read_line(&mut source_path);
            let source_path: &Path = Path::new(source_path.trim());

            print!("Enter the lyrics file's path: ");
            std::io::stdout().flush().unwrap();
            let mut lyrics_path = String::new();
            let _ = std::io::stdin().read_line(&mut lyrics_path);
            let lyrics_path: &Path = Path::new(lyrics_path.trim());

            print!("Enter the audio file's path: ");
            std::io::stdout().flush().unwrap();
            let mut song_name = String::new();
            let _ = std::io::stdin().read_line(&mut song_name);
            
            (source_path.to_owned(), lyrics_path.to_owned(), song_name.to_owned())
            
            
        }
    };
    let duration = Duration::from_secs_f64(
            MediaFileMetadata::new(&std::path::Path::new(&source_path)
        )
        .unwrap()
        ._duration.
        unwrap());
    let source = Decoder::new(
            fs::File::open(&source_path)
            .expect("Failed to read song file")
        )
        .unwrap();
    let mut lyrics_raw = fs::read_to_string(&lyrics_path).expect("Failed to read lyrics");

    let hyphenator = Standard::from_embedded(Language::EnglishGB).unwrap();
    let lyrics: Vec<Vec<String>> = lyrics_raw
        .lines()
        .map( |line|
            line.split(" ")
                .map(|wordstr|
                    hyphenator.hyphenate(wordstr)
                        .iter()
                        .map(|wordstr| 
                            wordstr
                                .to_owned()
                        )
                        .collect()
                        
                )
                .collect()
        )
        .collect(); //split the lyrics by lines and then by word, then convert each word into a String and stick the whole mess into a Vec<Vec<String>>
    let mut lyrics_timed: Vec<Vec<(String, Duration)>> = lyrics.iter().map(|line| line.iter().map(|word| (word.to_string(), Duration::default())).collect()).collect();
    
    //Play Song
    sink.append(source);
    println!("\x1B[32m Playing song!\x1B[0m");

    let current_duration = time::SystemTime::now();
    // Display Lyrics
    for (line_index, line) in lyrics.iter().enumerate() {

        //Display lines
        for (lyric_index, lyric) in line.iter().enumerate() {
            print!("\x1B[1A"); // Move cursor up
            print!("\x1B[2K \r"); // Clear current line
            print!("\x1B[31m"); // Set colour to red

            // Display Words
            for (lyric_print_index, _) in line.iter().enumerate() {
                if lyric_print_index == lyric_index {
                    print!("\x1B[0m"); // Reset test styling

                }

                print!("{} ", line[lyric_print_index]); // Add the current lyric

            }
            std::io::stdout().flush().unwrap(); // Print the whole thing
            std::io::stdin().read_line(&mut String::new()).unwrap(); // Hold for user input

            // Write the elapsed time from the beginning  of the song to the current lyric.
            
            lyrics_timed[line_index][lyric_index] = (lyric.to_string(), current_duration.elapsed().unwrap());
        }
    }

    sink.sleep_until_end();
    let lyrics_exportable_maybe = Value::from(
        lyrics_timed
            .iter()
            .map(|line|
                line.iter()
                    .map(|lyric|
                        [Value::from(lyric.0.to_string()), Value::from(lyric.1.as_secs_f64())])
                    .collect::<serde_json::Value>()
            ).collect::<serde_json::Value>()
    );
    
    let lyrics_exportable:String = serde_json::from_value(lyrics_exportable_maybe).unwrap();
    let lyrics_path = ProjectDirs::from("","","Karaoke-rs").unwrap().data_dir().join("lyrics/");
    println!("{:?}", fs::write(lyrics_path.join(format!("{song_name}.json")), lyrics_exportable).unwrap());
}