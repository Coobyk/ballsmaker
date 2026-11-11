fn main() {
    let mut seed = 0u64;
    let mut size = 512u32;
    let mut out = String::from("/tmp/out.svg");
    let mut hue = -1.0;
    let mut eyes = true;
    let mut dark = false;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => seed = args[i + 1].parse().unwrap(),
            "--size" => size = args[i + 1].parse().unwrap(),
            "--out" => out = args[i + 1].clone(),
            "--hue" => hue = args.get(i + 1).and_then(|v| v.parse::<f64>().ok()).unwrap_or(-1.0),
            "--dark" => dark = true,
            "--no-eyes" => eyes = false,
            _ => {}
        }
        i += 2;
    }
    std::fs::write(&out, verity_pfp::render_opts(seed, size, hue, eyes, dark).unwrap()).unwrap();
}
