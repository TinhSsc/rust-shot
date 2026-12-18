#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EncoderSupport {
    pub nvenc: bool,
    pub qsv: bool,
    pub mf: bool,
    pub vp9: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Ok,
    Heavy,
}

#[derive(Clone, Debug)]
pub struct OutputCheck {
    pub output_id: String,
    pub load: Load,
    pub percent: u32,
}

#[derive(Clone, Debug)]
pub struct CheckReport {
    pub threads: usize,
    pub ram_gb: f64,
    pub disk_free_gb: f64,
    pub encoders: EncoderSupport,
    pub load_percent: u32,
    pub outputs: Vec<OutputCheck>,
    pub deferred_suggested: bool,
}
