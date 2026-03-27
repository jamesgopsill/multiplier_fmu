use crate::fmi::{FMI2CallbackFunctions, FMI2Interface, FMI2Status, FMI2Type};
use std::ffi::c_void;

mod fmi;
mod macros;

struct Multiplier {
    _name: String,
    input: f64,
    multiplier: f64,
    output: f64,
}

impl Multiplier {
    fn new(name: String) -> Self {
        Self {
            _name: name,
            input: 0.0,
            multiplier: 0.0,
            output: 0.0,
        }
    }
}

impl FMI2Interface for Multiplier {
    fn instantiate<'a>(
        instance_name: &'a str,
        _fmu_type: FMI2Type,
        _guid: &'a str,
        _resource_location: &'a str,
        _functions: *const FMI2CallbackFunctions,
        _visible: bool,
        _logging_on: bool,
    ) -> Self {
        Self::new(instance_name.to_string())
    }

    fn do_step(
        &mut self,
        _current_communication_point: f64,
        _communication_step_size: f64,
        _no_set_fmu_state_prior_to_current_point: bool,
    ) -> FMI2Status {
        self.output = self.input * self.multiplier;
        FMI2Status::Ok
    }

    fn get_real(&mut self, vrs: &[u32], values: &mut [f64]) -> FMI2Status {
        for (i, vr) in vrs.iter().enumerate() {
            values[i] = match vr {
                0 => self.input,
                1 => self.multiplier,
                2 => self.output,
                _ => return FMI2Status::Error,
            }
        }
        FMI2Status::Ok
    }

    fn set_real(&mut self, vrs: &[u32], values: &[f64]) -> FMI2Status {
        for (i, vr) in vrs.iter().enumerate() {
            match vr {
                0 => self.input = values[i],
                1 => self.multiplier = values[i],
                2 => self.output = values[i],
                _ => return FMI2Status::Error,
            }
        }
        FMI2Status::Ok
    }
}

crate::generate_ffi!(Multiplier);
