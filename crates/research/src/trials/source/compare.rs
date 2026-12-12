use super::*;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SignedFraction {
    /// Decimal strings preserve signed values beyond JavaScript's integer range.
    pub numerator: String,
    pub denominator: String,
}

impl SignedFraction {
    pub(super) fn difference(
        candidate: ExactFraction,
        baseline: ExactFraction,
    ) -> Result<Self, String> {
        let negative = candidate
            .try_cmp(baseline)
            .map_err(|e| e.to_string())?
            .is_lt();
        let magnitude = if negative {
            baseline.sub(candidate)?
        } else {
            candidate.sub(baseline)?
        };
        Ok(Self {
            numerator: format!("{}{}", if negative { "-" } else { "" }, magnitude.numerator),
            denominator: magnitude.denominator.to_string(),
        })
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Pair {
    pub seed: u64,
    pub eligible: bool,
    pub damage_delta: Option<SignedFraction>,
    pub dps_delta: Option<SignedFraction>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Comparison {
    pub input_sha256: String,
    pub direction: String,
    pub complete: bool,
    pub baseline: Batch,
    pub candidate: Batch,
    pub pairs: Vec<Pair>,
    pub mean_damage_delta: Option<SignedFraction>,
    pub mean_dps_delta: Option<SignedFraction>,
    pub halt_diagnostic: Option<String>,
}

pub fn compare(baseline: &str, candidate: &str, request: &Request) -> Result<Comparison, String> {
    let left = request.prepare(baseline)?;
    let right = request.prepare(candidate)?;
    if context(&left)? != context(&right)? {
        return Err("comparison dummy/stop/combat assumption contexts differ".into());
    }
    let mut left_request = request.clone();
    // One combined budget, including trials that fail or do not retain a receipt.
    left_request.max_total_events = request.max_total_events / 2;
    left_request.max_receipt_bytes = request.max_receipt_bytes / 2;
    let baseline_report = batch(baseline, &left_request)?;
    let mut right_request = request.clone();
    right_request.max_total_events -= baseline_report.events_charged;
    right_request.max_receipt_bytes -= baseline_report.retained_receipt_bytes;
    let candidate_report = batch(candidate, &right_request)?;
    let mut halt_diagnostic = None;
    let mut delta = |metric: &str, candidate, baseline| {
        let error = match (candidate, baseline) {
            (Some(right), Some(left)) => match SignedFraction::difference(right, left) {
                Ok(value) => return Some(value),
                Err(_) => format!(
                    "exact comparison delta for {metric} exceeded u128 rational representation"
                ),
            },
            (None, None) => format!("missing baseline and candidate {metric} operands"),
            (None, _) => format!("missing candidate {metric} operand"),
            (_, None) => format!("missing baseline {metric} operand"),
        };
        halt_diagnostic.get_or_insert(error);
        None
    };
    let mut pairs = Vec::new();
    for seed in &request.seeds {
        let left = baseline_report.runs.iter().find(|run| run.seed == *seed);
        let right = candidate_report.runs.iter().find(|run| run.seed == *seed);
        let pair = match (left, right) {
            (Some(left), Some(right)) if left.eligible && right.eligible => {
                let left = left
                    .execution
                    .as_ref()
                    .ok_or("missing baseline execution")?;
                let right = right
                    .execution
                    .as_ref()
                    .ok_or("missing candidate execution")?;
                Pair {
                    seed: *seed,
                    eligible: true,
                    damage_delta: delta(
                        "damage",
                        Some(right.report.total_damage_exact),
                        Some(left.report.total_damage_exact),
                    ),
                    dps_delta: delta("dps", dps(right).ok(), dps(left).ok()),
                }
            }
            _ => Pair {
                seed: *seed,
                eligible: false,
                damage_delta: None,
                dps_delta: None,
            },
        };
        pairs.push(pair);
    }
    let all_eligible = pairs.iter().all(|pair| pair.eligible);
    let (mean_damage_delta, mean_dps_delta) = if all_eligible {
        (
            delta(
                "mean_damage",
                candidate_report.mean_damage,
                baseline_report.mean_damage,
            ),
            delta(
                "mean_dps",
                candidate_report.mean_dps,
                baseline_report.mean_dps,
            ),
        )
    } else {
        (None, None)
    };
    Ok(Comparison {
        input_sha256: identity(&[baseline.as_bytes(), candidate.as_bytes(), &encode(request)?]),
        direction: "candidate-minus-baseline".into(),
        complete: all_eligible && halt_diagnostic.is_none(),
        baseline: baseline_report,
        candidate: candidate_report,
        pairs,
        mean_damage_delta,
        mean_dps_delta,
        halt_diagnostic,
    })
}
