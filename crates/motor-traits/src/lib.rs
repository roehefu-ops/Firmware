#![no_std]

pub trait MotorDriver {
    type Error;
    fn set_speed(&mut self, speed: i16) -> Result<(), Self::Error>;
    fn set_stop(&mut self) -> Result<(), Self::Error>;
}

pub trait PwmPwmMotorDriver: MotorDriver {
    fn brake(&mut self) -> Result<(), <Self as MotorDriver>::Error>;
}
