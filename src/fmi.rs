#![allow(clippy::from_over_into)]
use std::ffi::{c_char, c_void};

#[repr(i32)]
pub enum FMI2Status {
    Ok = 0,
    Warning = 1,
    Discard = 2,
    Error = 3,
    Fatal = 4,
    Pending = 5,
}

#[repr(i32)]
pub enum FMI2Type {
    ModelExchange = 0,
    CoSimulation = 1,
}

#[repr(i32)]
pub enum FMI2StatusKind {
    DoStepStatus = 0,
    PendingStatus = 1,
    LastSuccessfulTime = 2,
    Terminated = 3,
}

pub(crate) trait FMI2Interface {
    fn instantiate<'a>(
        instance_name: &'a str,
        fmu_type: FMI2Type,
        guid: &'a str,
        resource_location: &'a str,
        functions: *const FMI2CallbackFunctions,
        visible: bool,
        logging_on: bool,
    ) -> Self;

    fn do_step(
        &mut self,
        _current_communication_point: f64,
        _communication_step_size: f64,
        _no_set_fmu_state_prior_to_current_point: bool,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_real(&mut self, _vrs: &[u32], _values: &mut [f64]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_integer(&mut self, _vrs: &[u32], _values: &mut [i32]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_boolean(&mut self, _vrs: &[u32], _values: &mut [i32]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_string(&mut self, _vrs: &[u32], _values: &[*mut c_char]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn setup_experiment(
        &mut self,
        _tolerance_defined: bool,
        _tolerance: f64,
        _start_time: f64,
        _stop_time_defined: bool,
        _stop_time: f64,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn enter_initialization_mode(&mut self) -> FMI2Status {
        FMI2Status::Ok
    }

    fn exit_initialization_mode(&mut self) -> FMI2Status {
        FMI2Status::Ok
    }

    fn terminate(&mut self) -> FMI2Status {
        FMI2Status::Ok
    }

    fn reset(&mut self) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_debug_logging(
        &mut self,
        _logging_on: bool,
        _n_categories: usize,
        _categories: String,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_real(&mut self, _vrs: &[u32], _values: &[f64]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_integer(&mut self, _vrs: &[u32], _values: &[i32]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_boolean(&mut self, _vrs: &[u32], _values: impl Iterator<Item = bool>) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_string<'a>(
        &mut self,
        _vrs: &[u32],
        _values: impl Iterator<Item = &'a str>,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_status(&mut self, _status_kind: FMI2StatusKind, _value: *mut FMI2Status) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_real_status(&mut self, _status_kind: FMI2StatusKind, _value: *mut f64) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_integer_status(&mut self, _status_kind: FMI2StatusKind, _value: *mut i32) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_boolean_status(&mut self, _status_kind: FMI2StatusKind, _value: *mut i32) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_string_status(
        &mut self,
        _status_kind: FMI2StatusKind,
        _value: *mut c_char,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn cancel_step(&mut self) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_real_input_derivatives(
        &self,
        _vrs: &[u32],
        _orders: &[i32],
        _values: &[f64],
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_real_output_derivatives(
        &mut self,
        _vrs: &[u32],
        _orders: &[i32],
        _values: &[f64],
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn serialized_fmu_state_size(
        &mut self,
        _state: *mut std::ffi::c_void,
        _size: *mut usize,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn serialize_fmu_state(
        &mut self,
        _state: *mut std::ffi::c_void,
        _serialized_state: &[u8],
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn deserialized_fmu_state(
        &mut self,
        _buffer: &[u8],
        _size: usize,
        _state: *mut *mut std::ffi::c_void,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_fmu_state(&mut self, _state: *mut c_void) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_fmu_state(&mut self, _state: *mut *mut c_void) -> FMI2Status {
        FMI2Status::Ok
    }

    fn free_fmu_state(&mut self, _state: *mut c_void) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_directional_derivative(
        &mut self,
        _v_known: &[u32],
        _v_unknown: &[u32],
        _dv_known: &[f64],
        _dv_unknown: &mut [f64],
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn enter_event_mode(&mut self) -> FMI2Status {
        FMI2Status::Ok
    }

    fn new_discrete_states(&mut self, _info: *mut FMI2EventInfo) -> FMI2Status {
        FMI2Status::Ok
    }

    fn enter_continuous_time_mode(&mut self) -> FMI2Status {
        FMI2Status::Ok
    }

    fn completed_integrator_step(
        &mut self,
        _no_prior: i32,
        _enter_event: *mut i32,
        _term: *mut i32,
    ) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_time(&mut self, _time: f64) -> FMI2Status {
        FMI2Status::Ok
    }

    fn set_continuous_states(&mut self, _x: &[f64]) -> FMI2Status {
        FMI2Status::Ok
    }
    fn get_derivatives(&mut self, _dx: &mut [f64]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_event_indicators(&mut self, _ei: &mut [f64]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_continuous_states(&mut self, _x: &mut [f64]) -> FMI2Status {
        FMI2Status::Ok
    }

    fn get_nominals_of_continuous_states(&mut self, _x: &mut [f64]) -> FMI2Status {
        FMI2Status::Ok
    }
}

#[repr(C)]
pub struct FMI2CallbackFunctions {
    pub logger: extern "C" fn(
        component_environment: *mut c_void,
        instance_name: *const c_char,
        status: i32,
        category: *const c_char,
        message: *const c_char,
        ...
    ),
    pub allocate_memory: extern "C" fn(n_obj: usize, size: usize) -> *mut c_void,
    pub free_memory: extern "C" fn(obj: *mut c_void),
    pub step_finished: extern "C" fn(component_environment: *mut c_void, status: i32),
    pub component_environment: *mut c_void,
}

#[repr(C)]
pub struct FMI2EventInfo {
    pub new_discrete_states_needed: i32,
    pub terminate_simulation: i32,
    pub nominals_of_continuous_states_changed: i32,
    pub values_of_continuous_states_changed: i32,
    pub next_event_time_defined: i32,
    pub next_event_time: f64,
}
