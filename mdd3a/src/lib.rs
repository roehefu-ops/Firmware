#![no_std]
use embedded_hal::pwm::SetDutyCycle;
use motor_traits::{MotorDriver, PwmPwmMotorDriver};

pub struct Mdd3a<P1: SetDutyCycle, P2: SetDutyCycle> {
    pwm_a: P1,
    pwm_b: P2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mdd3aError<E1, E2> {
    pub err1: Option<E1>,
    pub err2: Option<E2>,
}

impl<E1, E2> Mdd3aError<E1, E2> {
    fn from_results<T>(r1: Result<T, E1>, r2: Result<T, E2>) -> Result<(), Self> {
        match (r1.err(), r2.err()) {
            (None, None) => Ok(()),
            (err1, err2) => Err(Self { err1, err2 }),
        }
    }
}

impl<E1, E2> core::fmt::Display for Mdd3aError<E1, E2>
where
    E1: core::fmt::Display,
    E2: core::fmt::Display,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match (&self.err1, &self.err2) {
            (Some(e1), Some(e2)) => write!(f, "pwm_a: {e1}, pwm_b: {e2}"),
            (Some(e1), None) => write!(f, "pwm_a: {e1}"),
            (None, Some(e2)) => write!(f, "pwm_b: {e2}"),
            (None, None) => f.write_str("mdd3a error"),
        }
    }
}

impl<E1, E2> core::error::Error for Mdd3aError<E1, E2>
where
    E1: core::error::Error + 'static,
    E2: core::error::Error + 'static,
{
}

impl<P1: SetDutyCycle, P2: SetDutyCycle> MotorDriver for Mdd3a<P1, P2> {
    type Error = Mdd3aError<P1::Error, P2::Error>;

    fn set_stop(&mut self) -> Result<(), Self::Error> {
        let r1 = self.pwm_a.set_duty_cycle_fully_off();
        let r2 = self.pwm_b.set_duty_cycle_fully_off();
        Mdd3aError::from_results(r1, r2)
    }

    fn set_speed(&mut self, speed: i16) -> Result<(), Self::Error> {
        if speed == 0 {
            return self.set_stop();
        }
        let duty = speed.unsigned_abs();
        let (r1, r2) = if speed > 0 {
            (
                self.pwm_a.set_duty_cycle(duty),
                self.pwm_b.set_duty_cycle_fully_off(),
            )
        } else {
            (
                self.pwm_a.set_duty_cycle_fully_off(),
                self.pwm_b.set_duty_cycle(duty),
            )
        };
        Mdd3aError::from_results(r1, r2)
    }
}

impl<P1: SetDutyCycle, P2: SetDutyCycle> PwmPwmMotorDriver for Mdd3a<P1, P2> {
    fn brake(&mut self) -> Result<(), <Self as MotorDriver>::Error> {
        let r1 = self.pwm_a.set_duty_cycle_fully_on();
        let r2 = self.pwm_b.set_duty_cycle_fully_on();
        Mdd3aError::from_results(r1, r2)
    }
}