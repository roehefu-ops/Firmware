#![no_std]
use motor_traits::{MotorDriver, PwmPwmMotorDriver};

pub struct Mdd3a<P1: embedded_hal::pwm::SetDutyCycle, P2: embedded_hal::pwm::SetDutyCycle> {
    pwm_a: P1,
    pwm_b: P2,
}
#[derive(Debug)]
pub struct Mdd3aError<E1, E2> {
    pub err1: Option<E1>,
    pub err2: Option<E2>,
}
impl<P1: embedded_hal::pwm::SetDutyCycle, P2: embedded_hal::pwm::SetDutyCycle> MotorDriver
    for Mdd3a<P1, P2>
{
    type Error = Mdd3aError<P1::Error, P2::Error>;
    fn set_stop(&mut self) -> Result<(), Self::Error> {
        let err1 = self.pwm_a.set_duty_cycle_fully_off().err();
        let err2 = self.pwm_b.set_duty_cycle_fully_off().err();
        if err1.is_some() && err2.is_some() {
            Ok(())
        } else {
            Err(Mdd3aError { err1, err2 })
        }
    }
    fn set_speed(&mut self, speed: i16) -> Result<(), Self::Error> {
        let (err1, err2) = if speed == 0 {
            (
                self.pwm_a.set_duty_cycle_fully_off().err(),
                self.pwm_b.set_duty_cycle_fully_off().err(),
            )
        } else if speed.is_positive() {
            (
                self.pwm_a.set_duty_cycle(speed.unsigned_abs()).err(),
                self.pwm_b.set_duty_cycle_fully_off().err(),
            )
        } else {
            (
                self.pwm_a.set_duty_cycle_fully_off().err(),
                self.pwm_b.set_duty_cycle(speed.unsigned_abs()).err(),
            )
        };
        if err1.is_some() && err2.is_some() {
            Ok(())
        } else {
            Err(Mdd3aError { err1, err2 })
        }
    }
}
impl<P1: embedded_hal::pwm::SetDutyCycle, P2: embedded_hal::pwm::SetDutyCycle> PwmPwmMotorDriver
    for Mdd3a<P1, P2>
{
    fn brake(&mut self) -> Result<(), <Self as MotorDriver>::Error> {
        let err1 = self.pwm_a.set_duty_cycle_fully_on().err();
        let err2 = self.pwm_b.set_duty_cycle_fully_on().err();
        if err1.is_some() && err2.is_some() {
            Ok(())
        } else {
            Err(Mdd3aError { err1, err2 })
        }
    }
}
