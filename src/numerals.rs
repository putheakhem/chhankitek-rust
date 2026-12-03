const KHMER_DIGITS: [char; 10] = ['០', '១', '២', '៣', '៤', '៥', '៦', '៧', '៨', '៩'];

/// Trim leading and trailing whitespace, zero-width spaces (`U+200B`), and BOM (`U+FEFF`).
#[must_use]
pub fn trim_khmer_number(value: &str) -> &str {
    value.trim_matches(|ch: char| ch.is_whitespace() || ch == '\u{200B}' || ch == '\u{FEFF}')
}

/// Convert ASCII digits (`0`–`9`) in `input` to Khmer numerals (`០`–`៩`) and trim
/// surrounding whitespace and zero-width characters.
#[must_use]
pub fn to_khmer_numerals(input: impl AsRef<str>) -> String {
    let trimmed = trim_khmer_number(input.as_ref());
    let mut out = String::with_capacity(trimmed.len() * 3);

    for ch in trimmed.chars() {
        if let Some(digit) = ch.to_digit(10) {
            out.push(KHMER_DIGITS[digit as usize]);
        } else {
            out.push(ch);
        }
    }

    out
}

fn format_unsigned_khmer(mut value: u128, negative: bool) -> String {
    if value == 0 {
        return "០".to_owned();
    }

    let mut digits = [0_u8; 40];
    let mut len = 0;

    while value > 0 {
        digits[len] = (value % 10) as u8;
        value /= 10;
        len += 1;
    }

    let mut out = String::with_capacity(len * 3 + usize::from(negative));
    if negative {
        out.push('-');
    }

    for &d in digits[..len].iter().rev() {
        out.push(KHMER_DIGITS[usize::from(d)]);
    }

    out
}

/// Convert numbers and strings into Khmer numeral notation (`០`–`៩`).
pub trait ToKhmerNumerals {
    /// Format this value using Khmer numerals.
    #[must_use]
    fn to_khmer_numerals(&self) -> String;
}

impl ToKhmerNumerals for str {
    fn to_khmer_numerals(&self) -> String {
        to_khmer_numerals(self)
    }
}

impl ToKhmerNumerals for String {
    fn to_khmer_numerals(&self) -> String {
        to_khmer_numerals(self.as_str())
    }
}

macro_rules! impl_khmer_numerals_for_unsigned {
    ($($ty:ty),* $(,)?) => {
        $(
            impl ToKhmerNumerals for $ty {
                fn to_khmer_numerals(&self) -> String {
                    format_unsigned_khmer(u128::from(*self), false)
                }
            }
        )*
    };
}

macro_rules! impl_khmer_numerals_for_signed {
    ($($ty:ty),* $(,)?) => {
        $(
            impl ToKhmerNumerals for $ty {
                fn to_khmer_numerals(&self) -> String {
                    format_unsigned_khmer(self.unsigned_abs().into(), *self < 0)
                }
            }
        )*
    };
}

impl_khmer_numerals_for_unsigned!(u8, u16, u32, u64, u128);
impl_khmer_numerals_for_signed!(i8, i16, i32, i64, i128);

impl ToKhmerNumerals for usize {
    fn to_khmer_numerals(&self) -> String {
        format_unsigned_khmer(*self as u128, false)
    }
}

impl ToKhmerNumerals for isize {
    fn to_khmer_numerals(&self) -> String {
        format_unsigned_khmer(self.unsigned_abs() as u128, *self < 0)
    }
}
