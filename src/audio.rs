use chip8_core::Chip8;
use sdl2::{audio::{AudioCallback, AudioDevice, AudioSpecDesired}, AudioSubsystem};

const FREQUENCY: i32 = 44100;

pub struct SquareWave {
    phase_inc: f32,
    phase: f32,
    volume: f32
}

impl AudioCallback for SquareWave {
    type Channel = f32;

    fn callback(&mut self, out: &mut [Self::Channel]) {
        for x in out.iter_mut() {
            *x = if self.phase <= 0.5 {
                self.volume
            } else {
                -self.volume
            };
            self.phase = (self.phase + self.phase_inc) % 1.0;
        }
    }
}

pub fn init_audio(audio_subsystem: AudioSubsystem) -> AudioDevice<SquareWave> {
    let audio_spec = AudioSpecDesired {
        freq: Some(FREQUENCY),
        channels: Some(1),
        samples: None
    }; 

    audio_subsystem.open_playback(
        None,
        &audio_spec,
        |spec| {
            SquareWave {
                phase_inc: 440.0 / spec.freq as f32,
                phase: 0.0,
                volume: 0.25
            }
        }
    ).unwrap()
}

pub fn handle_audio(chip8: &Chip8, device: &AudioDevice<SquareWave>) {
    if chip8.get_st() > 0 {
        device.resume();
    } else {
        device.pause();
    }
}
