use verity_pfp::Fill;

fn main() {
    let mut seed = 0u64;
    let mut size = 512u32;
    let mut out = String::from("/tmp/out.svg");
    let mut fill = Fill::Auto;
    let mut eyes = true;
    let mut dark = false;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dark" => dark = true,
            "--no-eyes" => eyes = false,
            flag @ ("--seed" | "--size" | "--out" | "--hue") => {
                let v = args
                    .get(i + 1)
                    .unwrap_or_else(|| panic!("{flag} needs a value"));
                match flag {
                    "--seed" => seed = v.parse().unwrap(),
                    "--size" => size = v.parse().unwrap(),
                    "--out" => out = v.clone(),
                    _ => {
                        fill = match v.as_str() {
                            "ink" => Fill::Ink,
                            "auto" => Fill::Auto,
                            n => Fill::Hue(n.parse().unwrap()),
                        }
                    }
                }
                i += 1;
            }
            a => panic!("unknown flag {a}"),
        }
        i += 1;
    }
    std::fs::write(&out, verity_pfp::render_opts(seed, size, fill, eyes, dark)).unwrap();
}
