use std::time::{SystemTime, UNIX_EPOCH, Instant};
use std::io::{self, Write};
use std::hint::spin_loop;

fn main() {
    let base_inst = Instant::now();
    let base_time = SystemTime::now();

    let mut last = base_inst;
    let mut out = io::BufWriter::with_capacity(256 * 1024, io::stdout().lock());
    let mut buffer = [0u8; 32];

    loop {
        let now = Instant::now();
        let delta = now.duration_since(last);


        let sys_now = base_time + now.duration_since(base_inst);
        let dur = unsafe { sys_now.duration_since(UNIX_EPOCH).unwrap_unchecked() };

        let total_secs = dur.as_secs();
        let micros = dur.subsec_micros();

        let hours = (total_secs / 3600) % 24;
        let minutes = (total_secs / 60) % 60;
        let seconds = total_secs % 60;

        let millis = micros / 1_000;
        let micros_rem = micros % 1_000;

        // Format directly into buffer for better performance
        let len = format_time(&mut buffer, hours, minutes, seconds, millis, micros_rem);
        unsafe {
            out.write_all(&buffer[..len]).unwrap_unchecked();
            out.write_all(b"\n").unwrap_unchecked();
        }

        last = now;
        // if delta.as_micros() >= 1 {
        //
        // } else {
        //     spin_loop();
        // }
    }
}

#[inline(always)]
fn format_time(buf: &mut [u8; 32], hours: u64, minutes: u64, seconds: u64, millis: u32, micros: u32) -> usize {
    let mut pos = 0;

    // Format HH:MM:SS.mmm.uuu
    write_two_digits(buf, &mut pos, hours as u32);
    buf[pos] = b':';
    pos += 1;
    write_two_digits(buf, &mut pos, minutes as u32);
    buf[pos] = b':';
    pos += 1;
    write_two_digits(buf, &mut pos, seconds as u32);
    buf[pos] = b'.';
    pos += 1;
    write_three_digits(buf, &mut pos, millis);
    buf[pos] = b'.';
    pos += 1;
    write_three_digits(buf, &mut pos, micros);

    pos
}

#[inline(always)]
fn write_two_digits(buf: &mut [u8], pos: &mut usize, val: u32) {
    let tens = (val / 10) as u8;
    let ones = (val % 10) as u8;
    buf[*pos] = b'0' + tens;
    buf[*pos + 1] = b'0' + ones;
    *pos += 2;
}

#[inline(always)]
fn write_three_digits(buf: &mut [u8], pos: &mut usize, val: u32) {
    let hundreds = (val / 100) as u8;
    let tens = ((val / 10) % 10) as u8;
    let ones = (val % 10) as u8;
    buf[*pos] = b'0' + hundreds;
    buf[*pos + 1] = b'0' + tens;
    buf[*pos + 2] = b'0' + ones;
    *pos += 3;
}
