use socketcan::{CanSocket, CanFrame, EmbeddedFrame, Result, StandardId, Socket};
use std::thread;
use std::time::Duration;

fn main() -> Result<()> {
    // Open a *blocking* CAN socket on interface "vcan0".
    // If opening fails, return the error immediately.
    let socket = CanSocket::open("vcan0")?;
    
    for i in 0..10 {
        let id = StandardId::new(0x123).unwrap();   // StandardId::new validates the integer (fits in 11 bits).
                                                    // unwrap() panics if it’s not valid.
        
        let frame = CanFrame::new(id, &[i;8]).unwrap(); // CanFrame::new returns an Option<CanFrame>.
                                                        // unwrap() panics if payload length is invalid.

        socket.write_frame(&frame)?;   /* In sync mode, write_frame is blocking.
                                       It borrows the frame (&frame) instead of taking ownership.
                                       Returns a std::io::Result, so `?` propagates errors. */

        println!("Sent the frame: {:?}", frame);

        thread::sleep(Duration::from_millis(500));  // In sync code we use std::thread::sleep (blocking).
    }

    Ok(())
}
