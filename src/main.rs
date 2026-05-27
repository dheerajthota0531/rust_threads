use std::collections::HashMap;
use std::time::Duration;
use std::{fs, io};
use std::fs::{File};

use std::thread;
use std::path::PathBuf;
use std::sync::{Arc,Mutex};
use std::io::prelude::*;

// fn main() -> std::io::Result<()>{
//     let results:Arc<Mutex<HashMap<PathBuf, usize>>> = Arc::new(Mutex::new(HashMap::new()));
//     let mut handles = vec![];

//     for entry in fs::read_dir("./tests")?{
//         let dir = entry?;
//         let mut f = File::open(dir.path())?;
//         let mut s = String::new();
//         f.read_to_string(&mut s)?;
//         let word_count = s.split_whitespace().count();
//         let result = Arc::clone(&results);
       
//         let clonned = thread::spawn(move || {
//              let mut  map = results.lock().unwrap();
//             map.insert(dir.path(), word_count)

//         });
//         handles.push(clonned);
//     }

//     Ok(())
// }














fn main() -> std::io::Result<()> {

   let results = Arc::new(Mutex::new(HashMap::<PathBuf, usize>::new()));
    let mut handles = vec![];
    for entry in fs::read_dir("./tests")? {

        
        let dir = entry?;
        let mut f = File::open(dir.path())?;
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        let word_count = s.split_whitespace().count();

        let result = Arc::clone(&results);
        let  clonned = thread::spawn(move ||{
            let mut map = result.lock().unwrap();
            map.insert(dir.path(), word_count);
            thread::sleep(Duration::from_secs(1));
            
        });
        

        handles.push(clonned);
       
    }
     
        for handle in handles  {
            handle.join().unwrap();
        }
        let map = results.lock().unwrap();
        let mut sorted: Vec<(&PathBuf, &usize)> = map.iter().collect();
            sorted.sort_by(|a, b| b.1.cmp(a.1));

            for (path, count) in sorted {
                println!("{:?} => {}", path, count);
            }
   

    Ok(())
}


