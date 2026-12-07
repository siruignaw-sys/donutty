use std::f64::consts::PI;
use std::io::{self, BufWriter, Write};
use std::thread;
use std::time::Duration;
use terminal_size::{Height, Width, terminal_size};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;


fn main() -> io::Result<()> {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    }).expect("Error setting Ctrl-C handler");
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    let mut a = 1.0;
    let mut b = 1.0;
    write!(out, "\x1b[?1049h\x1b[?25l")?;
    out.flush()?;
    while running.load(Ordering::SeqCst) {
        let mut buffer = String::new();

        buffer.push_str("\x1b[H");
        let mut term_width = 80.0;
        let mut term_height = 24.0;
        if let Some((Width(w), Height(h))) = terminal_size() {
             term_width = w as f64;
             term_height = h as f64;
        }
        let frame = render_frame(a, b, term_width, term_height);
        let mut x = 0;
        let mut y = 0;
        while y < frame[x].len() {
            let mut r: Vec<char> = vec![];
            while x < frame.len() {
                r.push(frame[x][y]);
                x += 1;
            }
            let s: String = r.into_iter().collect();
            if y == frame[0].len() - 1 {
                buffer.push_str(&format!("{}", s));
            }
            else {
                buffer.push_str(&format!("{}\n", s));
            }
            x = 0;
            y += 1;
        }
        a += 0.07;
        b += 0.03;
        out.write_all(buffer.as_bytes())?;
        out.flush()?;
        thread::sleep(Duration::from_millis((1.0/30.0 * 1000.0) as u64));
    }
    write!(out, "\x1b[?1049l\x1b[?25h")?;
    out.flush()?;
    Ok(())
}

fn render_frame(a: f64, b: f64, screen_width: f64, screen_height: f64) -> Vec<Vec<char>> {
    let theta_spacing = 0.07;
    let phi_spacing = 0.02;
    let r1 = 1.0;
    let r2 = 2.0;
    let k2 = 5.0;
    let k1 = (screen_width * k2 * 3.0 / (8.0 * (r1 + r2)))
        .min(2.0 * screen_height * k2 * 3.0 / (8.0 * (r1 + r2)));
    let lights: Vec<char> = vec!['.', ',', '-', '~', ':', ';', '=', '!', '*', '#', '$', '@'];
    let (cos_a, sin_a) = (a.cos(), a.sin());
    let (cos_b, sin_b) = (b.cos(), b.sin());

    let mut output = vec![vec![' '; screen_height as usize]; screen_width as usize];
    let mut zbuffer = vec![vec![0.0; screen_height as usize]; screen_width as usize];

    let mut theta = 0.0;
    while theta < 2.0 * PI {
        let (costheta, sintheta) = (theta.cos(), theta.sin());
        let mut phi: f64 = 0.0;
        while phi < 2.0 * PI {
            let (cosphi, sinphi) = (phi.cos(), phi.sin());

            let circlex = r2 + r1 * costheta;
            let circley = r1 * sintheta;

            let x = circlex * (cos_b * cosphi + sin_a * sin_b * sinphi) 
                - circley * cos_a * sin_b;
            let y = circlex * (sin_b * cosphi - sin_a * cos_b * sinphi) 
                + circley * cos_a * cos_b;
            let z = k2 + cos_a * circlex * sinphi + circley * sin_a;
            let ooz = 1.0/z;

            let xp = (screen_width / 2.0  + k1 * ooz * x) as i32 as usize;
            let yp = (screen_height / 2.0 - k1/2.0 * ooz * y) as i32 as usize;

            let l = cosphi * costheta * sin_b - cos_a * costheta * sinphi - sin_a 
                * sintheta + cos_b * (cos_a * sintheta - costheta * sin_a * sinphi);
            
            if l > 0.0 {
                if xp < zbuffer.len()  && yp < zbuffer[xp].len() {
                    if ooz > zbuffer[xp][yp] {
                            zbuffer[xp][yp] = ooz;
                            let luminance_index = l*8.0;
                            output[xp][yp] = lights[luminance_index as i32 as usize] as char;
                    }
                }
            }
            phi += phi_spacing;
        }
        theta += theta_spacing;
    }
    return output;
}
