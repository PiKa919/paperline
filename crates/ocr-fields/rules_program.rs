#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Op {
    Stop,
    Char(u16, u16),
    Literal(u16, u16),
    Run(u16, u16),
    Split(u16, u16),
    Dispatch(u16),
    Save(u16, u16),
    Start(u16),
    End(u16),
    Boundary(bool, u16),
    Look(u16, u16),
}

impl Op {
    pub(super) fn decode([code, x, y]: [u16; 3]) -> Self {
        match code {
            0 => Self::Stop,
            1 => Self::Char(x, y),
            2 => Self::Literal(x, y),
            3 => Self::Run(x, y),
            4 => Self::Split(x, y),
            5 => Self::Dispatch(x),
            6 => Self::Save(x, y),
            7 => Self::Start(x),
            8 => Self::End(x),
            9 => Self::Boundary(x != 0, y),
            10 => Self::Look(x, y),
            _ => unreachable!("unknown generated rule opcode"),
        }
    }
}
