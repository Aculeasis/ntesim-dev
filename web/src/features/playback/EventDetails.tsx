import { tr, locale } from '../../domain/locale';
import { useState, type ReactNode } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import { SourceView } from '../../components/ui/SourceView';
import { format } from '../../components/ui/format';
import type { SourceExecution } from '../../domain/contracts/source';
import type { ReplayEvent } from '../../domain/replay/events';
import { eventLocation } from '../../domain/replay/source';
import { display } from '../../domain/localization';
import { fraction } from '../../domain/reports/statistics';
import { percent } from './inspection';
import { breakSummary, eventHeading } from './eventLogRows';

function eventDescription(execution: SourceExecution, e: ReplayEvent) {
  const report = execution.report;
  const fields: [string, string][] = [];
  const hit = e.hit;
  const grants = e.fanout?.recipients ?? (e.grant ? [e.grant] : []);
  const exactCharge = e.grant?.source === 'reaction_charge' && e.trace?.data?.exact_raw;
  let summary = e.detail;
  if (hit) {
    summary =
      BigInt(hit.rounded_damage).toLocaleString(locale) +
      ' ' +
      tr('damage') +
      (hit.critical ? ' ' + tr('· CRIT') : '');
    fields.push([tr('Target'), String(hit.target_index + 1)]);
    const fixedRate = report.metadata_catalog?.[hit.metadata_id]?.packet.fixed_crit_rate;
    if (hit.break_contribution || fixedRate === '0/1') {
      summary += ' · ' + tr('Cannot crit');
      fields.push([tr('Before rounding'), format(fraction(hit.damage), 3)]);
    } else {
      fields.push(
        [tr('CRIT Rate'), percent(hit.crit_rate)],
        [tr('Non-critical damage'), format(fraction(hit.non_crit_damage))],
        [tr('Critical damage'), format(fraction(hit.crit_damage))],
      );
    }
    fields.push([tr('HP lost'), format(hit.applied_hp_loss)]);
  } else if (grants.length && !exactCharge) {
    summary = grants.some((g) => g.retained > 0) ? tr('Energy gained') : tr('Energy charge');
    for (const g of grants) {
      const partial =
        g.gross === 0 &&
        (g.charge_remainder_before ?? '0/1') !== (g.charge_remainder_after ?? '0/1');
      fields.push([
        display.actor(g.recipient_actor_index, report.final_actor_states),
        format(g.energy_before) +
          ' → ' +
          format(g.energy_after) +
          (partial ? ' · ' + tr('partial charge') : ' (+' + format(g.retained) + ')') +
          (g.overflow ? ' · ' + format(g.overflow) + ' ' + tr('overflow') : ''),
      ]);
    }
  } else if (e.admitted) {
    summary = tr('Ability used');
    fields.push([
      tr('Energy'),
      format(e.admitted.energy_before) + ' → ' + format(e.admitted.energy_after),
    ]);
  }
  const location = eventLocation(execution, e);
  let snippet = '';
  if (location) {
    // Locations may cover just the input token. Include its immediate command context.
    const start = Math.max(0, location.offset - 80);
    const prefix = execution.source
      .slice(start, location.offset)
      .split(/[;{}\r\n]/)
      .at(-1)!;
    const suffix = execution.source
      .slice(location.offset, location.offset + 160)
      .split(/[;{}\r\n]/)[0];
    snippet = (prefix + suffix).trim();
  }
  return { summary, fields, location, snippet };
}

export function EventDetails({
  execution,
  event,
  timestamp,
  onViewScript,
  calculationControl,
  calculationText,
}: {
  execution: SourceExecution;
  event: ReplayEvent;
  timestamp: string;
  onViewScript?: () => void;
  calculationControl?: ReactNode;
  calculationText?: string;
}) {
  const [showScript, setShowScript] = useState(false);
  const [copyStatus, setCopyStatus] = useState<'copied' | 'manual'>();
  const { summary, fields, location, snippet } = eventDescription(execution, event);
  const heading = eventHeading(event, execution.report);
  const description = breakSummary(event) ?? summary;
  const copyText = () =>
    [
      timestamp + ' · ' + heading,
      description,
      ...fields.map(([name, value]) => name + '  ' + value),
      ...(calculationText ? [calculationText] : []),
      ...(location ? [tr('Line') + ' ' + location.line + ' · ' + snippet] : []),
    ].join('\n');
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(copyText());
      setCopyStatus('copied');
    } catch {
      setCopyStatus('manual');
    }
  };
  return (
    <aside className="replay-inspector event-inspector" aria-label={tr('Event details')}>
      <div className="event-description">
        <div>
          <time>{timestamp}</time>
          <h3>{heading}</h3>
          {location && (
            <div className="event-source">
              <span>
                {tr('Line') + ' '}
                {location.line}
              </span>{' '}
              <code>{snippet}</code>
            </div>
          )}
        </div>
        <div>
          <p>{description}</p>
          {fields.length > 0 && (
            <dl>
              {fields.map(([label, value]) => (
                <div key={label}>
                  <dt>{label}</dt>
                  <dd>{value}</dd>
                </div>
              ))}
            </dl>
          )}
        </div>
        {copyStatus === 'manual' && (
          <textarea
            readOnly
            className="executed-source"
            aria-label={tr('Select and copy text')}
            value={copyText()}
            ref={(field) => field?.select()}
            onBlur={() => setCopyStatus(undefined)}
          />
        )}
      </div>
      <div className="inspection-actions">
        {calculationControl}
        {location && (
          <button
            onClick={() => {
              onViewScript?.();
              setShowScript(true);
            }}
          >
            {tr('View script')}
          </button>
        )}
        <span role="status">{copyStatus === 'copied' && tr('Copied')}</span>
        <button onClick={() => void copy()}>{tr('Copy')}</button>
      </div>
      {showScript && (
        <Dialog
          id="executed-script"
          title={tr('Executed script')}
          onClose={() => setShowScript(false)}
        >
          <SourceView execution={execution} event={event} />
        </Dialog>
      )}
    </aside>
  );
}
