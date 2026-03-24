#![deny(self_type_conversion)]
//@ edition:2024

mod b {
    #[cfg(any(target_arch = "avr", target_arch = "msp430"))]
    mod foo {
        pub type Int = i16;
        pub type Float = f32;
    }
    #[cfg(not(any(target_arch = "avr", target_arch = "msp430")))]
    mod foo {
        pub type Int = i32;
        pub type Float = f64;
    }

    mod qux {
        pub type Trigger = u64;
    }

    use self::foo::Int;
    use self::foo::Float;
    use self::qux::Trigger;

    pub fn baz() {
        let x: Int = 1;
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: i32 = x.into(); //~ ERROR: useless conversion
        let y: Float = 1.;
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: f64 = y.into(); //~ ERROR: useless conversion
        let z: Trigger = 1;
        let _: u64 = z.into();
        //~^ ERROR useless conversion to the same type: `u64`

        let x: Option<Int> = Some(1);
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: Option<i32> = x.map(Into::into); //~ ERROR: useless conversion
        let y: Option<Float> = Some(1.);
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: Option<f64> = y.map(Into::into); //~ ERROR: useless conversion
        let z: Option<Trigger> = Some(1);
        let _: Option<u64> = z.map(Into::into);
        //~^ ERROR useless conversion to the same type: `u64`

        let x: Result<Int, ()> = Ok(1);
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: Result<i32, ()> = x.map(Into::into); //~ ERROR: useless conversion
        let y: Result<Float, ()> = Ok(1.);
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: Result<f64, ()> = y.map(Into::into); //~ ERROR: useless conversion
        let z: Result<Trigger, ()> = Ok(1);
        let _: Result<u64, ()> = z.map(Into::into);
        //~^ ERROR useless conversion to the same type: `u64`

        let x: Result<(), Int> = Err(1);
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: Result<(), i32> = x.map_err(Into::into); //~ ERROR: useless conversion
        let y: Result<(), Float> = Err(1.);
        // FIXME: should not lint because `foo` is behind `cfg`
        let _: Result<(), f64> = y.map_err(Into::into); //~ ERROR: useless conversion
        let z: Result<(), Trigger> = Err(1);
        let _: Result<(), u64> = z.map_err(Into::into);
        //~^ ERROR useless conversion to the same type: `u64`
    }
}

fn main() {
    b::baz();
}
