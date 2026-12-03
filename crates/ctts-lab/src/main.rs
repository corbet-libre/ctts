use ort::session::Session;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let env = ort::environment::init().with_name("lab").build().unwrap();
    for p in &args[1..] {
        let s = Session::builder(&env).unwrap().commit_from_file(p).unwrap();
        println!("== {p}");
        for i in s.inputs() { println!("  in  {:?}", i); }
        for o in s.outputs() { println!("  out {:?}", o); }
    }
}
