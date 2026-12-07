// HACK: We round to the nearest Very Small Decimal
// to reduce writing out floating point accumulation
// errors to files (mostly relevant for xml formats)
const ROUNDING: usize = 65_536; // 2 ^ 16

pub(super) fn round_float_decimal(value: f32) -> f32 {
    let place = ROUNDING as f32;

    // Round only the fractional part, we do not want to
    // lose any float precision in case a user for some
    // reason has very very large float numbers in files
    let whole = value.trunc();
    let fract = (value.fract() * place).round() / place;

    whole + fract
}

/**
    Validates the keypoint times given to a sequence constructor, the way
    Roblox constructors do it: there must be between 2 and 20 keypoints,
    ordered by time, with the first at time 0 and the last at time 1.

    The first and last times may be off from 0 and 1 by a tiny amount, since
    Roblox also allows that, and it is easy to get from float arithmetic.
*/
pub(super) fn validate_sequence_times(kind: &str, times: &[f32]) -> mlua::Result<()> {
    const MAX_KEYPOINTS: usize = 20;
    const END_TOLERANCE: f32 = 1e-4;

    let error = |message: String| Err(mlua::Error::RuntimeError(message));
    if times.len() > MAX_KEYPOINTS {
        error(format!("{kind}.new(): table is too long."))
    } else if times.len() < 2 {
        error(format!("{kind}: requires at least 2 keypoints"))
    } else if times.windows(2).any(|pair| matches!(pair, [a, b] if b < a)) {
        error(format!("{kind}: all keypoints must be ordered by time"))
    } else if times.first().is_some_and(|t| t.abs() > END_TOLERANCE) {
        error(format!("{kind} must start at time=0.0"))
    } else if times
        .last()
        .is_some_and(|t| (t - 1.0).abs() > END_TOLERANCE)
    {
        error(format!("{kind} must end at time=1.0"))
    } else {
        Ok(())
    }
}
