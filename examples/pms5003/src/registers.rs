/// Root block of the Pms5003Registers driver
#[derive(Debug)]
pub struct Pms5003Registers<I> {
    pub(crate) interface: I,
    #[doc(hidden)]
    base_address: u8,
}
impl<I> Pms5003Registers<I> {
    /// Create a new instance of the block based on device interface
    pub const fn new(interface: I) -> Self {
        Self { interface, base_address: 0 }
    }
    /// A reference to the interface used to communicate with the device
    pub(crate) fn interface(&mut self) -> &mut I {
        &mut self.interface
    }
    /// Read all readable register values in this block from the device.
    /// The callback is called for each of them.
    /// Any registers in child blocks are not included.
    ///
    /// The callback has three arguments:
    ///
    /// - The address of the register
    /// - The name of the register (with index for repeated registers)
    /// - The read value from the register
    ///
    /// This is useful for e.g. debug printing all values.
    /// The given [field_sets::FieldSetValue] has a Debug and Format implementation that forwards to the concrete type
    /// the lies within so it can be printed without matching on it.
    #[allow(unused_mut)]
    #[allow(unused_variables)]
    pub fn read_all_registers(
        &mut self,
        mut callback: impl FnMut(u8, &'static str, field_sets::FieldSetValue),
    ) -> Result<(), I::Error>
    where
        I: ::device_driver::RegisterInterface<AddressType = u8>,
    {
        Ok(())
    }
    /// Read all readable register values in this block from the device.
    /// The callback is called for each of them.
    /// Any registers in child blocks are not included.
    ///
    /// The callback has three arguments:
    ///
    /// - The address of the register
    /// - The name of the register (with index for repeated registers)
    /// - The read value from the register
    ///
    /// This is useful for e.g. debug printing all values.
    /// The given [field_sets::FieldSetValue] has a Debug and Format implementation that forwards to the concrete type
    /// the lies within so it can be printed without matching on it.
    #[allow(unused_mut)]
    #[allow(unused_variables)]
    pub async fn read_all_registers_async(
        &mut self,
        mut callback: impl FnMut(u8, &'static str, field_sets::FieldSetValue),
    ) -> Result<(), I::Error>
    where
        I: ::device_driver::AsyncRegisterInterface<AddressType = u8>,
    {
        Ok(())
    }
    /// Measurement frames pushed by the sensor while it is in active mode. Framing is decoded in `src/driver.rs`, not here.
    pub fn active_mode_read(
        &mut self,
    ) -> ::device_driver::BufferOperation<'_, I, u8, ::device_driver::RO> {
        let address = self.base_address + 0;
        ::device_driver::BufferOperation::<
            '_,
            I,
            u8,
            ::device_driver::RO,
        >::new(self.interface(), address as u8)
    }
    /// Switch the sensor between passive and active reporting. The sensor echoes the command back.
    pub fn change_mode(
        &mut self,
    ) -> ::device_driver::CommandOperation<
        '_,
        I,
        u8,
        field_sets::ChangeModeFieldsIn,
        field_sets::ChangeModeFieldsOut,
    > {
        let address = self.base_address + 225;
        ::device_driver::CommandOperation::<
            '_,
            I,
            u8,
            field_sets::ChangeModeFieldsIn,
            field_sets::ChangeModeFieldsOut,
        >::new(self.interface(), address as u8)
    }
    /// Request a single measurement while in passive mode. The framing bytes and checksum are stripped by the interface, so this field set covers only the 24 payload bytes.
    pub fn read_in_passive_mode(
        &mut self,
    ) -> ::device_driver::CommandOperation<
        '_,
        I,
        u8,
        (),
        field_sets::ReadInPassiveModeFieldsOut,
    > {
        let address = self.base_address + 226;
        ::device_driver::CommandOperation::<
            '_,
            I,
            u8,
            (),
            field_sets::ReadInPassiveModeFieldsOut,
        >::new(self.interface(), address as u8)
    }
    /// Put the sensor to sleep or wake it up. The sensor echoes the command back.
    pub fn sleep_set(
        &mut self,
    ) -> ::device_driver::CommandOperation<
        '_,
        I,
        u8,
        field_sets::SleepSetFieldsIn,
        field_sets::SleepSetFieldsOut,
    > {
        let address = self.base_address + 228;
        ::device_driver::CommandOperation::<
            '_,
            I,
            u8,
            field_sets::SleepSetFieldsIn,
            field_sets::SleepSetFieldsOut,
        >::new(self.interface(), address as u8)
    }
}
/// Module containing the generated fieldsets of the registers and commands
pub mod field_sets {
    #[allow(unused_imports)]
    use super::*;
    /// Switch the sensor between passive and active reporting. The sensor echoes the command back.
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChangeModeFieldsIn {
        /// The internal bits
        bits: [u8; 2],
    }
    impl ::device_driver::FieldSet for ChangeModeFieldsIn {
        const SIZE_BITS: u32 = 16;
        fn new_with_zero() -> Self {
            Self::new_zero()
        }
        fn get_inner_buffer(&self) -> &[u8] {
            &self.bits
        }
        fn get_inner_buffer_mut(&mut self) -> &mut [u8] {
            &mut self.bits
        }
    }
    impl ChangeModeFieldsIn {
        /// Create a new instance, loaded with the reset value (if any)
        pub const fn new() -> Self {
            Self { bits: [0, 0] }
        }
        /// Create a new instance, loaded with all zeroes
        pub const fn new_zero() -> Self {
            Self { bits: [0; 2] }
        }
        ///Read the `mode` field of the register.
        ///
        /// Which reporting mode the sensor should use.
        pub fn mode(&self) -> super::Mode {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 0, 16)
            };
            unsafe { raw.try_into().unwrap_unchecked() }
        }
        ///Write the `mode` field of the register.
        ///
        /// Which reporting mode the sensor should use.
        pub fn set_mode(&mut self, value: super::Mode) {
            let raw = value.into();
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 0, 16, &mut self.bits)
            };
        }
    }
    impl From<[u8; 2]> for ChangeModeFieldsIn {
        fn from(bits: [u8; 2]) -> Self {
            Self { bits }
        }
    }
    impl From<ChangeModeFieldsIn> for [u8; 2] {
        fn from(val: ChangeModeFieldsIn) -> Self {
            val.bits
        }
    }
    impl core::fmt::Debug for ChangeModeFieldsIn {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
            let mut d = f.debug_struct("ChangeModeFieldsIn");
            d.field("mode", &self.mode());
            d.finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChangeModeFieldsIn {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "ChangeModeFieldsIn {{ ");
            defmt::write!(f, "mode: {}, ", & self.mode());
            defmt::write!(f, "}}");
        }
    }
    impl core::ops::BitAnd for ChangeModeFieldsIn {
        type Output = Self;
        fn bitand(mut self, rhs: Self) -> Self::Output {
            self &= rhs;
            self
        }
    }
    impl core::ops::BitAndAssign for ChangeModeFieldsIn {
        fn bitand_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l &= *r;
            }
        }
    }
    impl core::ops::BitOr for ChangeModeFieldsIn {
        type Output = Self;
        fn bitor(mut self, rhs: Self) -> Self::Output {
            self |= rhs;
            self
        }
    }
    impl core::ops::BitOrAssign for ChangeModeFieldsIn {
        fn bitor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l |= *r;
            }
        }
    }
    impl core::ops::BitXor for ChangeModeFieldsIn {
        type Output = Self;
        fn bitxor(mut self, rhs: Self) -> Self::Output {
            self ^= rhs;
            self
        }
    }
    impl core::ops::BitXorAssign for ChangeModeFieldsIn {
        fn bitxor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l ^= *r;
            }
        }
    }
    impl core::ops::Not for ChangeModeFieldsIn {
        type Output = Self;
        fn not(mut self) -> Self::Output {
            for val in self.bits.iter_mut() {
                *val = !*val;
            }
            self
        }
    }
    /// Switch the sensor between passive and active reporting. The sensor echoes the command back.
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChangeModeFieldsOut {
        /// The internal bits
        bits: [u8; 2],
    }
    impl ::device_driver::FieldSet for ChangeModeFieldsOut {
        const SIZE_BITS: u32 = 16;
        fn new_with_zero() -> Self {
            Self::new_zero()
        }
        fn get_inner_buffer(&self) -> &[u8] {
            &self.bits
        }
        fn get_inner_buffer_mut(&mut self) -> &mut [u8] {
            &mut self.bits
        }
    }
    impl ChangeModeFieldsOut {
        /// Create a new instance, loaded with the reset value (if any)
        pub const fn new() -> Self {
            Self { bits: [0, 0] }
        }
        /// Create a new instance, loaded with all zeroes
        pub const fn new_zero() -> Self {
            Self { bits: [0; 2] }
        }
        ///Read the `mode` field of the register.
        ///
        /// The mode the sensor echoed back.
        pub fn mode(&self) -> super::Mode {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 0, 16)
            };
            unsafe { raw.try_into().unwrap_unchecked() }
        }
        ///Write the `mode` field of the register.
        ///
        /// The mode the sensor echoed back.
        pub fn set_mode(&mut self, value: super::Mode) {
            let raw = value.into();
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 0, 16, &mut self.bits)
            };
        }
    }
    impl From<[u8; 2]> for ChangeModeFieldsOut {
        fn from(bits: [u8; 2]) -> Self {
            Self { bits }
        }
    }
    impl From<ChangeModeFieldsOut> for [u8; 2] {
        fn from(val: ChangeModeFieldsOut) -> Self {
            val.bits
        }
    }
    impl core::fmt::Debug for ChangeModeFieldsOut {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
            let mut d = f.debug_struct("ChangeModeFieldsOut");
            d.field("mode", &self.mode());
            d.finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChangeModeFieldsOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "ChangeModeFieldsOut {{ ");
            defmt::write!(f, "mode: {}, ", & self.mode());
            defmt::write!(f, "}}");
        }
    }
    impl core::ops::BitAnd for ChangeModeFieldsOut {
        type Output = Self;
        fn bitand(mut self, rhs: Self) -> Self::Output {
            self &= rhs;
            self
        }
    }
    impl core::ops::BitAndAssign for ChangeModeFieldsOut {
        fn bitand_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l &= *r;
            }
        }
    }
    impl core::ops::BitOr for ChangeModeFieldsOut {
        type Output = Self;
        fn bitor(mut self, rhs: Self) -> Self::Output {
            self |= rhs;
            self
        }
    }
    impl core::ops::BitOrAssign for ChangeModeFieldsOut {
        fn bitor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l |= *r;
            }
        }
    }
    impl core::ops::BitXor for ChangeModeFieldsOut {
        type Output = Self;
        fn bitxor(mut self, rhs: Self) -> Self::Output {
            self ^= rhs;
            self
        }
    }
    impl core::ops::BitXorAssign for ChangeModeFieldsOut {
        fn bitxor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l ^= *r;
            }
        }
    }
    impl core::ops::Not for ChangeModeFieldsOut {
        type Output = Self;
        fn not(mut self) -> Self::Output {
            for val in self.bits.iter_mut() {
                *val = !*val;
            }
            self
        }
    }
    /// Request a single measurement while in passive mode. The framing bytes and checksum are stripped by the interface, so this field set covers only the 24 payload bytes.
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ReadInPassiveModeFieldsOut {
        /// The internal bits
        bits: [u8; 24],
    }
    impl ::device_driver::FieldSet for ReadInPassiveModeFieldsOut {
        const SIZE_BITS: u32 = 192;
        fn new_with_zero() -> Self {
            Self::new_zero()
        }
        fn get_inner_buffer(&self) -> &[u8] {
            &self.bits
        }
        fn get_inner_buffer_mut(&mut self) -> &mut [u8] {
            &mut self.bits
        }
    }
    impl ReadInPassiveModeFieldsOut {
        /// Create a new instance, loaded with the reset value (if any)
        pub const fn new() -> Self {
            Self {
                bits: [
                    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                    0,
                ],
            }
        }
        /// Create a new instance, loaded with all zeroes
        pub const fn new_zero() -> Self {
            Self { bits: [0; 24] }
        }
        ///Read the `pm_1_0_standard` field of the register.
        ///
        /// PM1.0 in ug/m3, CF=1 standard particle.
        pub fn pm_1_0_standard(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 176, 192)
            };
            raw
        }
        ///Read the `pm_2_5_standard` field of the register.
        ///
        /// PM2.5 in ug/m3, CF=1 standard particle.
        pub fn pm_2_5_standard(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 160, 176)
            };
            raw
        }
        ///Read the `pm_10_standard` field of the register.
        ///
        /// PM10 in ug/m3, CF=1 standard particle.
        pub fn pm_10_standard(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 144, 160)
            };
            raw
        }
        ///Read the `pm_1_0_atmospheric` field of the register.
        ///
        /// PM1.0 in ug/m3, atmospheric environment.
        pub fn pm_1_0_atmospheric(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 128, 144)
            };
            raw
        }
        ///Read the `pm_2_5_atmospheric` field of the register.
        ///
        /// PM2.5 in ug/m3, atmospheric environment.
        pub fn pm_2_5_atmospheric(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 112, 128)
            };
            raw
        }
        ///Read the `pm_10_atmospheric` field of the register.
        ///
        /// PM10 in ug/m3, atmospheric environment.
        pub fn pm_10_atmospheric(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 96, 112)
            };
            raw
        }
        ///Read the `particles_0_3_um` field of the register.
        ///
        /// Particles above 0.3um in 0.1L of air.
        pub fn particles_0_3_um(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 80, 96)
            };
            raw
        }
        ///Read the `particles_0_5_um` field of the register.
        ///
        /// Particles above 0.5um in 0.1L of air.
        pub fn particles_0_5_um(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 64, 80)
            };
            raw
        }
        ///Read the `particles_1_0_um` field of the register.
        ///
        /// Particles above 1.0um in 0.1L of air.
        pub fn particles_1_0_um(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 48, 64)
            };
            raw
        }
        ///Read the `particles_2_5_um` field of the register.
        ///
        /// Particles above 2.5um in 0.1L of air.
        pub fn particles_2_5_um(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 32, 48)
            };
            raw
        }
        ///Read the `particles_5_0_um` field of the register.
        ///
        /// Particles above 5.0um in 0.1L of air.
        pub fn particles_5_0_um(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 16, 32)
            };
            raw
        }
        ///Read the `particles_10_um` field of the register.
        ///
        /// Particles above 10um in 0.1L of air.
        pub fn particles_10_um(&self) -> u16 {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 0, 16)
            };
            raw
        }
        ///Write the `pm_1_0_standard` field of the register.
        ///
        /// PM1.0 in ug/m3, CF=1 standard particle.
        pub fn set_pm_1_0_standard(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 176, 192, &mut self.bits)
            };
        }
        ///Write the `pm_2_5_standard` field of the register.
        ///
        /// PM2.5 in ug/m3, CF=1 standard particle.
        pub fn set_pm_2_5_standard(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 160, 176, &mut self.bits)
            };
        }
        ///Write the `pm_10_standard` field of the register.
        ///
        /// PM10 in ug/m3, CF=1 standard particle.
        pub fn set_pm_10_standard(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 144, 160, &mut self.bits)
            };
        }
        ///Write the `pm_1_0_atmospheric` field of the register.
        ///
        /// PM1.0 in ug/m3, atmospheric environment.
        pub fn set_pm_1_0_atmospheric(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 128, 144, &mut self.bits)
            };
        }
        ///Write the `pm_2_5_atmospheric` field of the register.
        ///
        /// PM2.5 in ug/m3, atmospheric environment.
        pub fn set_pm_2_5_atmospheric(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 112, 128, &mut self.bits)
            };
        }
        ///Write the `pm_10_atmospheric` field of the register.
        ///
        /// PM10 in ug/m3, atmospheric environment.
        pub fn set_pm_10_atmospheric(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 96, 112, &mut self.bits)
            };
        }
        ///Write the `particles_0_3_um` field of the register.
        ///
        /// Particles above 0.3um in 0.1L of air.
        pub fn set_particles_0_3_um(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 80, 96, &mut self.bits)
            };
        }
        ///Write the `particles_0_5_um` field of the register.
        ///
        /// Particles above 0.5um in 0.1L of air.
        pub fn set_particles_0_5_um(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 64, 80, &mut self.bits)
            };
        }
        ///Write the `particles_1_0_um` field of the register.
        ///
        /// Particles above 1.0um in 0.1L of air.
        pub fn set_particles_1_0_um(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 48, 64, &mut self.bits)
            };
        }
        ///Write the `particles_2_5_um` field of the register.
        ///
        /// Particles above 2.5um in 0.1L of air.
        pub fn set_particles_2_5_um(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 32, 48, &mut self.bits)
            };
        }
        ///Write the `particles_5_0_um` field of the register.
        ///
        /// Particles above 5.0um in 0.1L of air.
        pub fn set_particles_5_0_um(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 16, 32, &mut self.bits)
            };
        }
        ///Write the `particles_10_um` field of the register.
        ///
        /// Particles above 10um in 0.1L of air.
        pub fn set_particles_10_um(&mut self, value: u16) {
            let raw = value;
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 0, 16, &mut self.bits)
            };
        }
    }
    impl From<[u8; 24]> for ReadInPassiveModeFieldsOut {
        fn from(bits: [u8; 24]) -> Self {
            Self { bits }
        }
    }
    impl From<ReadInPassiveModeFieldsOut> for [u8; 24] {
        fn from(val: ReadInPassiveModeFieldsOut) -> Self {
            val.bits
        }
    }
    impl core::fmt::Debug for ReadInPassiveModeFieldsOut {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
            let mut d = f.debug_struct("ReadInPassiveModeFieldsOut");
            d.field("pm_1_0_standard", &self.pm_1_0_standard());
            d.field("pm_2_5_standard", &self.pm_2_5_standard());
            d.field("pm_10_standard", &self.pm_10_standard());
            d.field("pm_1_0_atmospheric", &self.pm_1_0_atmospheric());
            d.field("pm_2_5_atmospheric", &self.pm_2_5_atmospheric());
            d.field("pm_10_atmospheric", &self.pm_10_atmospheric());
            d.field("particles_0_3_um", &self.particles_0_3_um());
            d.field("particles_0_5_um", &self.particles_0_5_um());
            d.field("particles_1_0_um", &self.particles_1_0_um());
            d.field("particles_2_5_um", &self.particles_2_5_um());
            d.field("particles_5_0_um", &self.particles_5_0_um());
            d.field("particles_10_um", &self.particles_10_um());
            d.finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ReadInPassiveModeFieldsOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "ReadInPassiveModeFieldsOut {{ ");
            defmt::write!(f, "pm_1_0_standard: {=u16}, ", & self.pm_1_0_standard());
            defmt::write!(f, "pm_2_5_standard: {=u16}, ", & self.pm_2_5_standard());
            defmt::write!(f, "pm_10_standard: {=u16}, ", & self.pm_10_standard());
            defmt::write!(
                f, "pm_1_0_atmospheric: {=u16}, ", & self.pm_1_0_atmospheric()
            );
            defmt::write!(
                f, "pm_2_5_atmospheric: {=u16}, ", & self.pm_2_5_atmospheric()
            );
            defmt::write!(f, "pm_10_atmospheric: {=u16}, ", & self.pm_10_atmospheric());
            defmt::write!(f, "particles_0_3_um: {=u16}, ", & self.particles_0_3_um());
            defmt::write!(f, "particles_0_5_um: {=u16}, ", & self.particles_0_5_um());
            defmt::write!(f, "particles_1_0_um: {=u16}, ", & self.particles_1_0_um());
            defmt::write!(f, "particles_2_5_um: {=u16}, ", & self.particles_2_5_um());
            defmt::write!(f, "particles_5_0_um: {=u16}, ", & self.particles_5_0_um());
            defmt::write!(f, "particles_10_um: {=u16}, ", & self.particles_10_um());
            defmt::write!(f, "}}");
        }
    }
    impl core::ops::BitAnd for ReadInPassiveModeFieldsOut {
        type Output = Self;
        fn bitand(mut self, rhs: Self) -> Self::Output {
            self &= rhs;
            self
        }
    }
    impl core::ops::BitAndAssign for ReadInPassiveModeFieldsOut {
        fn bitand_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l &= *r;
            }
        }
    }
    impl core::ops::BitOr for ReadInPassiveModeFieldsOut {
        type Output = Self;
        fn bitor(mut self, rhs: Self) -> Self::Output {
            self |= rhs;
            self
        }
    }
    impl core::ops::BitOrAssign for ReadInPassiveModeFieldsOut {
        fn bitor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l |= *r;
            }
        }
    }
    impl core::ops::BitXor for ReadInPassiveModeFieldsOut {
        type Output = Self;
        fn bitxor(mut self, rhs: Self) -> Self::Output {
            self ^= rhs;
            self
        }
    }
    impl core::ops::BitXorAssign for ReadInPassiveModeFieldsOut {
        fn bitxor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l ^= *r;
            }
        }
    }
    impl core::ops::Not for ReadInPassiveModeFieldsOut {
        type Output = Self;
        fn not(mut self) -> Self::Output {
            for val in self.bits.iter_mut() {
                *val = !*val;
            }
            self
        }
    }
    /// Put the sensor to sleep or wake it up. The sensor echoes the command back.
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SleepSetFieldsIn {
        /// The internal bits
        bits: [u8; 2],
    }
    impl ::device_driver::FieldSet for SleepSetFieldsIn {
        const SIZE_BITS: u32 = 16;
        fn new_with_zero() -> Self {
            Self::new_zero()
        }
        fn get_inner_buffer(&self) -> &[u8] {
            &self.bits
        }
        fn get_inner_buffer_mut(&mut self) -> &mut [u8] {
            &mut self.bits
        }
    }
    impl SleepSetFieldsIn {
        /// Create a new instance, loaded with the reset value (if any)
        pub const fn new() -> Self {
            Self { bits: [0, 0] }
        }
        /// Create a new instance, loaded with all zeroes
        pub const fn new_zero() -> Self {
            Self { bits: [0; 2] }
        }
        ///Read the `wake` field of the register.
        ///
        /// Whether the sensor should be running or asleep.
        pub fn wake(&self) -> super::PowerState {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 0, 16)
            };
            unsafe { raw.try_into().unwrap_unchecked() }
        }
        ///Write the `wake` field of the register.
        ///
        /// Whether the sensor should be running or asleep.
        pub fn set_wake(&mut self, value: super::PowerState) {
            let raw = value.into();
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 0, 16, &mut self.bits)
            };
        }
    }
    impl From<[u8; 2]> for SleepSetFieldsIn {
        fn from(bits: [u8; 2]) -> Self {
            Self { bits }
        }
    }
    impl From<SleepSetFieldsIn> for [u8; 2] {
        fn from(val: SleepSetFieldsIn) -> Self {
            val.bits
        }
    }
    impl core::fmt::Debug for SleepSetFieldsIn {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
            let mut d = f.debug_struct("SleepSetFieldsIn");
            d.field("wake", &self.wake());
            d.finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SleepSetFieldsIn {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "SleepSetFieldsIn {{ ");
            defmt::write!(f, "wake: {}, ", & self.wake());
            defmt::write!(f, "}}");
        }
    }
    impl core::ops::BitAnd for SleepSetFieldsIn {
        type Output = Self;
        fn bitand(mut self, rhs: Self) -> Self::Output {
            self &= rhs;
            self
        }
    }
    impl core::ops::BitAndAssign for SleepSetFieldsIn {
        fn bitand_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l &= *r;
            }
        }
    }
    impl core::ops::BitOr for SleepSetFieldsIn {
        type Output = Self;
        fn bitor(mut self, rhs: Self) -> Self::Output {
            self |= rhs;
            self
        }
    }
    impl core::ops::BitOrAssign for SleepSetFieldsIn {
        fn bitor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l |= *r;
            }
        }
    }
    impl core::ops::BitXor for SleepSetFieldsIn {
        type Output = Self;
        fn bitxor(mut self, rhs: Self) -> Self::Output {
            self ^= rhs;
            self
        }
    }
    impl core::ops::BitXorAssign for SleepSetFieldsIn {
        fn bitxor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l ^= *r;
            }
        }
    }
    impl core::ops::Not for SleepSetFieldsIn {
        type Output = Self;
        fn not(mut self) -> Self::Output {
            for val in self.bits.iter_mut() {
                *val = !*val;
            }
            self
        }
    }
    /// Put the sensor to sleep or wake it up. The sensor echoes the command back.
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SleepSetFieldsOut {
        /// The internal bits
        bits: [u8; 2],
    }
    impl ::device_driver::FieldSet for SleepSetFieldsOut {
        const SIZE_BITS: u32 = 16;
        fn new_with_zero() -> Self {
            Self::new_zero()
        }
        fn get_inner_buffer(&self) -> &[u8] {
            &self.bits
        }
        fn get_inner_buffer_mut(&mut self) -> &mut [u8] {
            &mut self.bits
        }
    }
    impl SleepSetFieldsOut {
        /// Create a new instance, loaded with the reset value (if any)
        pub const fn new() -> Self {
            Self { bits: [0, 0] }
        }
        /// Create a new instance, loaded with all zeroes
        pub const fn new_zero() -> Self {
            Self { bits: [0; 2] }
        }
        ///Read the `wake` field of the register.
        ///
        /// The state the sensor echoed back.
        pub fn wake(&self) -> super::PowerState {
            let raw = unsafe {
                ::device_driver::ops::load_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(&self.bits, 0, 16)
            };
            unsafe { raw.try_into().unwrap_unchecked() }
        }
        ///Write the `wake` field of the register.
        ///
        /// The state the sensor echoed back.
        pub fn set_wake(&mut self, value: super::PowerState) {
            let raw = value.into();
            unsafe {
                ::device_driver::ops::store_lsb0::<
                    u16,
                    ::device_driver::ops::BE,
                >(raw, 0, 16, &mut self.bits)
            };
        }
    }
    impl From<[u8; 2]> for SleepSetFieldsOut {
        fn from(bits: [u8; 2]) -> Self {
            Self { bits }
        }
    }
    impl From<SleepSetFieldsOut> for [u8; 2] {
        fn from(val: SleepSetFieldsOut) -> Self {
            val.bits
        }
    }
    impl core::fmt::Debug for SleepSetFieldsOut {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
            let mut d = f.debug_struct("SleepSetFieldsOut");
            d.field("wake", &self.wake());
            d.finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SleepSetFieldsOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "SleepSetFieldsOut {{ ");
            defmt::write!(f, "wake: {}, ", & self.wake());
            defmt::write!(f, "}}");
        }
    }
    impl core::ops::BitAnd for SleepSetFieldsOut {
        type Output = Self;
        fn bitand(mut self, rhs: Self) -> Self::Output {
            self &= rhs;
            self
        }
    }
    impl core::ops::BitAndAssign for SleepSetFieldsOut {
        fn bitand_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l &= *r;
            }
        }
    }
    impl core::ops::BitOr for SleepSetFieldsOut {
        type Output = Self;
        fn bitor(mut self, rhs: Self) -> Self::Output {
            self |= rhs;
            self
        }
    }
    impl core::ops::BitOrAssign for SleepSetFieldsOut {
        fn bitor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l |= *r;
            }
        }
    }
    impl core::ops::BitXor for SleepSetFieldsOut {
        type Output = Self;
        fn bitxor(mut self, rhs: Self) -> Self::Output {
            self ^= rhs;
            self
        }
    }
    impl core::ops::BitXorAssign for SleepSetFieldsOut {
        fn bitxor_assign(&mut self, rhs: Self) {
            for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
                *l ^= *r;
            }
        }
    }
    impl core::ops::Not for SleepSetFieldsOut {
        type Output = Self;
        fn not(mut self) -> Self::Output {
            for val in self.bits.iter_mut() {
                *val = !*val;
            }
            self
        }
    }
    /// Enum containing all possible field set types
    pub enum FieldSetValue {
        /// Switch the sensor between passive and active reporting. The sensor echoes the command back.
        ChangeModeFieldsIn(ChangeModeFieldsIn),
        /// Switch the sensor between passive and active reporting. The sensor echoes the command back.
        ChangeModeFieldsOut(ChangeModeFieldsOut),
        /// Request a single measurement while in passive mode. The framing bytes and checksum are stripped by the interface, so this field set covers only the 24 payload bytes.
        ReadInPassiveModeFieldsOut(ReadInPassiveModeFieldsOut),
        /// Put the sensor to sleep or wake it up. The sensor echoes the command back.
        SleepSetFieldsIn(SleepSetFieldsIn),
        /// Put the sensor to sleep or wake it up. The sensor echoes the command back.
        SleepSetFieldsOut(SleepSetFieldsOut),
    }
    impl core::fmt::Debug for FieldSetValue {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            match self {
                Self::ChangeModeFieldsIn(val) => core::fmt::Debug::fmt(val, f),
                Self::ChangeModeFieldsOut(val) => core::fmt::Debug::fmt(val, f),
                Self::ReadInPassiveModeFieldsOut(val) => core::fmt::Debug::fmt(val, f),
                Self::SleepSetFieldsIn(val) => core::fmt::Debug::fmt(val, f),
                Self::SleepSetFieldsOut(val) => core::fmt::Debug::fmt(val, f),
                #[allow(unreachable_patterns)]
                _ => unreachable!(),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for FieldSetValue {
        fn format(&self, f: defmt::Formatter) {
            match self {
                Self::ChangeModeFieldsIn(val) => defmt::Format::format(val, f),
                Self::ChangeModeFieldsOut(val) => defmt::Format::format(val, f),
                Self::ReadInPassiveModeFieldsOut(val) => defmt::Format::format(val, f),
                Self::SleepSetFieldsIn(val) => defmt::Format::format(val, f),
                Self::SleepSetFieldsOut(val) => defmt::Format::format(val, f),
            }
        }
    }
    impl From<ChangeModeFieldsIn> for FieldSetValue {
        fn from(val: ChangeModeFieldsIn) -> Self {
            Self::ChangeModeFieldsIn(val)
        }
    }
    impl From<ChangeModeFieldsOut> for FieldSetValue {
        fn from(val: ChangeModeFieldsOut) -> Self {
            Self::ChangeModeFieldsOut(val)
        }
    }
    impl From<ReadInPassiveModeFieldsOut> for FieldSetValue {
        fn from(val: ReadInPassiveModeFieldsOut) -> Self {
            Self::ReadInPassiveModeFieldsOut(val)
        }
    }
    impl From<SleepSetFieldsIn> for FieldSetValue {
        fn from(val: SleepSetFieldsIn) -> Self {
            Self::SleepSetFieldsIn(val)
        }
    }
    impl From<SleepSetFieldsOut> for FieldSetValue {
        fn from(val: SleepSetFieldsOut) -> Self {
            Self::SleepSetFieldsOut(val)
        }
    }
}
/// Reporting mode of the sensor.
#[repr(u16)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    Passive = 0,
    Active = 1,
    Unknown(u16) = 2,
}
impl From<u16> for Mode {
    fn from(val: u16) -> Self {
        match val {
            0 => Self::Passive,
            1 => Self::Active,
            val => Self::Unknown(val),
        }
    }
}
impl From<Mode> for u16 {
    fn from(val: Mode) -> Self {
        match val {
            Mode::Passive => 0,
            Mode::Active => 1,
            Mode::Unknown(num) => num,
        }
    }
}
/// Whether the fan and laser diode are running.
#[repr(u16)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PowerState {
    Sleep = 0,
    Wake = 1,
    Unknown(u16) = 2,
}
impl From<u16> for PowerState {
    fn from(val: u16) -> Self {
        match val {
            0 => Self::Sleep,
            1 => Self::Wake,
            val => Self::Unknown(val),
        }
    }
}
impl From<PowerState> for u16 {
    fn from(val: PowerState) -> Self {
        match val {
            PowerState::Sleep => 0,
            PowerState::Wake => 1,
            PowerState::Unknown(num) => num,
        }
    }
}
