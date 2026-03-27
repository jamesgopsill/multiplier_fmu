#[macro_export]
macro_rules! generate_ffi {
    ($t: ty) => {
        fn str_from_c_char<'a>(ptr: *const std::ffi::c_char) -> &'a str {
            let c_str = unsafe { std::ffi::CStr::from_ptr(ptr) };
            c_str.to_str().unwrap()
        }

        fn c_char_to_string(c: *const std::ffi::c_char) -> String {
            if c.is_null() {
                String::new()
            } else {
                unsafe { std::ffi::CStr::from_ptr(c).to_string_lossy().into_owned() }
            }
        }

        fn i32_to_bool(i: i32) -> bool {
            match (i) {
                0 => false,
                _ => true,
            }
        }

        fn struct_from_component<'a>(ptr: *mut c_void) -> &'a mut $t
        where
            $t: FMI2Interface,
        {
            unsafe { &mut *(ptr as *mut $t) }
        }

        fn mask_ints_as_bools(ints: &[i32]) -> impl Iterator<Item = bool> + '_ {
            ints.iter().map(|&x| x != 0)
        }

        fn mask_c_chars_as_strs(
            c_chars: &[*const std::ffi::c_char],
        ) -> impl Iterator<Item = &str> + '_ {
            c_chars.iter().map(|&c| str_from_c_char(c))
        }

        /// # Safety
        /// I have manually checked I do not define these names anywhere else and
        /// the macros is called once (could there be a compile time check?)
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2GetTypesPlatform() -> *const std::ffi::c_char {
            c"default".as_ptr() as *const std::ffi::c_char
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2GetVersion() -> *const std::ffi::c_char {
            c"2.0".as_ptr() as *const std::ffi::c_char
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2Instantiate(
            instance_name: *const std::ffi::c_char,
            fmu_type: $crate::fmi::FMI2Type,
            guid: *const std::ffi::c_char,
            resource_location: *const std::ffi::c_char,
            functions: *const $crate::fmi::FMI2CallbackFunctions,
            visible: i32,
            logging_on: i32,
        ) -> *mut c_void {
            let instance_name = str_from_c_char(instance_name);
            let guid = str_from_c_char(guid);
            let resource_location = str_from_c_char(resource_location);
            let visible = i32_to_bool(visible);
            let logging_on = i32_to_bool(logging_on);
            let instance = <$t as FMI2Interface>::instantiate(
                instance_name,
                fmu_type,
                guid,
                resource_location,
                functions,
                visible,
                logging_on,
            );
            let instance = Box::new(instance);
            Box::into_raw(instance) as *mut c_void
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2DoStep(
            c: *mut std::ffi::c_void,
            current_communication_point: f64,
            communication_step_size: f64,
            no_set_fmu_state_prior_to_current_point: i32,
        ) -> $crate::fmi::FMI2Status {
            let n = i32_to_bool(no_set_fmu_state_prior_to_current_point);
            let model = struct_from_component(c);
            model.do_step(current_communication_point, communication_step_size, n)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetReal(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *mut f64,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values = unsafe { std::slice::from_raw_parts_mut(value, nvr) };
            let model = struct_from_component(c);
            model.get_real(vrs, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2FreeInstance(component: *mut std::ffi::c_void) {
            if !component.is_null() {
                let _ = unsafe { Box::from_raw(component as *mut $t) };
            }
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetupExperiment(
            c: *mut std::ffi::c_void,
            tolerance_defined: i32,
            tolerance: f64,
            start_time: f64,
            stop_time_defined: i32,
            stop_time: f64,
        ) -> $crate::fmi::FMI2Status {
            let tolerance_defined = i32_to_bool(tolerance_defined);
            let stop_time_defined = i32_to_bool(stop_time_defined);
            let model = struct_from_component(c);
            model.setup_experiment(
                tolerance_defined,
                tolerance,
                start_time,
                stop_time_defined,
                stop_time,
            )
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2EnterInitializationMode(
            c: *mut std::ffi::c_void,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.enter_initialization_mode()
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2ExitInitializationMode(
            c: *mut std::ffi::c_void,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.exit_initialization_mode()
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2Terminate(
            c: *mut std::ffi::c_void,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.terminate()
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2Reset(c: *mut std::ffi::c_void) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.reset()
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetDebugLogging(
            c: *mut std::ffi::c_void,
            logging_on: i32,
            n_categories: usize,
            categories: *const std::ffi::c_char,
        ) -> $crate::fmi::FMI2Status {
            let categories = c_char_to_string(categories);
            let logging_on = i32_to_bool(logging_on);
            let model = struct_from_component(c);
            model.set_debug_logging(logging_on, n_categories, categories)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetInteger(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *mut i32,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values = unsafe { std::slice::from_raw_parts_mut(value, nvr) };
            let model = struct_from_component(c);
            model.get_integer(vrs, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetBoolean(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *mut i32,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values = unsafe { std::slice::from_raw_parts_mut(value, nvr) };
            let model = struct_from_component(c);
            model.get_boolean(vrs, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetString(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *mut *mut std::ffi::c_char,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values = unsafe { std::slice::from_raw_parts_mut(value, nvr) };
            let model = struct_from_component(c);
            model.get_string(vrs, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetReal(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *const f64,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values = unsafe { std::slice::from_raw_parts(value, nvr) };
            let model = struct_from_component(c);
            model.set_real(vrs, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetInteger(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *const i32,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values = unsafe { std::slice::from_raw_parts(value, nvr) };
            let model = struct_from_component(c);
            model.set_integer(vrs, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetBoolean(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *const i32,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values = unsafe { std::slice::from_raw_parts(value, nvr) };
            // Zero allocation bools
            let mask = mask_ints_as_bools(values);
            let model = struct_from_component(c);
            model.set_boolean(vrs, mask)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetString(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            value: *const *const std::ffi::c_char,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let values: &[*const std::ffi::c_char] =
                unsafe { std::slice::from_raw_parts(value, nvr) };
            let strs = mask_c_chars_as_strs(values);
            let model = struct_from_component(c);
            model.set_string(vrs, strs)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetStatus(
            c: *mut std::ffi::c_void,
            status_kind: $crate::fmi::FMI2StatusKind,
            value: *mut $crate::fmi::FMI2Status,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.get_status(status_kind, value)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetRealStatus(
            c: *mut std::ffi::c_void,
            status_kind: $crate::fmi::FMI2StatusKind,
            value: *mut f64,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.get_real_status(status_kind, value)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetIntegerStatus(
            c: *mut std::ffi::c_void,
            status_kind: $crate::fmi::FMI2StatusKind,
            value: *mut i32,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.get_integer_status(status_kind, value)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetBooleanStatus(
            c: *mut std::ffi::c_void,
            status_kind: $crate::fmi::FMI2StatusKind,
            value: *mut i32,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.get_boolean_status(status_kind, value)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetStringStatus(
            c: *mut std::ffi::c_void,
            status_kind: $crate::fmi::FMI2StatusKind,
            value: *mut std::ffi::c_char,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.get_string_status(status_kind, value)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2CancelStep(
            c: *mut std::ffi::c_void,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.cancel_step()
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetRealInputDerivatives(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            order: *const i32,
            value: *const f64,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let orders = unsafe { std::slice::from_raw_parts(order, nvr) };
            let values = unsafe { std::slice::from_raw_parts(value, nvr) };
            let model = struct_from_component(c);
            model.set_real_input_derivatives(vrs, orders, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetRealOutputDerivatives(
            c: *mut std::ffi::c_void,
            vr: *const u32,
            nvr: usize,
            order: *const i32,
            value: *mut f64,
        ) -> $crate::fmi::FMI2Status {
            let vrs = unsafe { std::slice::from_raw_parts(vr, nvr) };
            let orders = unsafe { std::slice::from_raw_parts(order, nvr) };
            let values = unsafe { std::slice::from_raw_parts(value, nvr) };
            let model = struct_from_component(c);
            model.get_real_output_derivatives(vrs, orders, values)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SerializedFMUstateSize(
            c: *mut std::ffi::c_void,
            state: *mut std::ffi::c_void,
            size: *mut usize,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.serialized_fmu_state_size(state, size)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SerializeFMUstate(
            c: *mut std::ffi::c_void,
            state: *mut std::ffi::c_void,
            serialized_state: *mut u8, // fmi2Byte is u8
            size: usize,
        ) -> $crate::fmi::FMI2Status {
            let buffer = unsafe { std::slice::from_raw_parts_mut(serialized_state, size) };
            let model = struct_from_component(c);
            model.serialize_fmu_state(state, buffer)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2DeSerializeFMUstate(
            c: *mut std::ffi::c_void,
            serialized_state: *const u8, // fmi2Byte is u8
            size: usize,
            state: *mut *mut std::ffi::c_void,
        ) -> $crate::fmi::FMI2Status {
            let buffer = unsafe { std::slice::from_raw_parts(serialized_state, size) };
            let model = struct_from_component(c);
            model.deserialized_fmu_state(buffer, size, state)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2GetFMUstate(
            c: *mut std::ffi::c_void,
            state: *mut *mut c_void,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.get_fmu_state(state)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2SetFMUstate(
            component: *mut std::ffi::c_void,
            state: *mut c_void,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(component);
            model.set_fmu_state(state)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2FreeFMUstate(
            component: *mut std::ffi::c_void,
            state: *mut c_void,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(component);
            model.free_fmu_state(state)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetDirectionalDerivative(
            component: *mut c_void,
            v_unknown_ptr: *const u32,
            n_unknown: usize,
            v_known_ptr: *const u32,
            n_known: usize,
            dv_known_ptr: *const f64,
            dv_unknown_mut_ptr: *mut f64,
        ) -> $crate::fmi::FMI2Status {
            let v_unknown = if n_unknown > 0 {
                unsafe { std::slice::from_raw_parts(v_unknown_ptr, n_unknown) }
            } else {
                &[]
            };

            let dv_unknown = if n_unknown > 0 {
                unsafe { std::slice::from_raw_parts_mut(dv_unknown_mut_ptr, n_unknown) }
            } else {
                &mut []
            };

            let v_known = if n_known > 0 {
                unsafe { std::slice::from_raw_parts(v_known_ptr, n_known) }
            } else {
                &[]
            };

            let dv_known = if n_known > 0 {
                unsafe { std::slice::from_raw_parts(dv_known_ptr, n_known) }
            } else {
                &[]
            };

            let model = struct_from_component(component);
            model.get_directional_derivative(v_known, v_unknown, dv_known, dv_unknown)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2EnterEventMode(c: *mut c_void) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.enter_event_mode()
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2NewDiscreteStates(
            c: *mut c_void,
            info: *mut $crate::fmi::FMI2EventInfo,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.new_discrete_states(info)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2EnterContinuousTimeMode(c: *mut c_void) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.enter_continuous_time_mode()
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2CompletedIntegratorStep(
            c: *mut c_void,
            no_prior: i32,
            enter_event: *mut i32,
            term: *mut i32,
        ) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.completed_integrator_step(no_prior, enter_event, term)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub extern "C" fn fmi2SetTime(c: *mut c_void, time: f64) -> $crate::fmi::FMI2Status {
            let model = struct_from_component(c);
            model.set_time(time)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2SetContinuousStates(
            c: *mut c_void,
            x: *const f64,
            nx: usize,
        ) -> $crate::fmi::FMI2Status {
            let x = if nx > 0 {
                unsafe { std::slice::from_raw_parts(x, nx) }
            } else {
                &[]
            };
            let model = struct_from_component(c);
            model.set_continuous_states(x)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetDerivatives(
            c: *mut c_void,
            dx: *mut f64,
            nx: usize,
        ) -> $crate::fmi::FMI2Status {
            let dx = if nx > 0 {
                unsafe { std::slice::from_raw_parts_mut(dx, nx) }
            } else {
                &mut []
            };
            let model = struct_from_component(c);
            model.get_derivatives(dx)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetEventIndicators(
            c: *mut c_void,
            ei: *mut f64,
            ni: usize,
        ) -> $crate::fmi::FMI2Status {
            let ei = if ni > 0 {
                unsafe { std::slice::from_raw_parts_mut(ei, ni) }
            } else {
                &mut []
            };
            let model = struct_from_component(c);
            model.get_event_indicators(ei)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetContinuousStates(
            c: *mut c_void,
            x: *mut f64,
            nx: usize,
        ) -> $crate::fmi::FMI2Status {
            let x = if nx > 0 {
                unsafe { std::slice::from_raw_parts_mut(x, nx) }
            } else {
                &mut []
            };
            let model = struct_from_component(c);
            model.get_continuous_states(x)
        }

        /// # Safety
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn fmi2GetNominalsOfContinuousStates(
            c: *mut c_void,
            x: *mut f64,
            nx: usize,
        ) -> $crate::fmi::FMI2Status {
            let x = if nx > 0 {
                unsafe { std::slice::from_raw_parts_mut(x, nx) }
            } else {
                &mut []
            };
            let model = struct_from_component(c);
            model.get_nominals_of_continuous_states(x)
        }
    };
}
