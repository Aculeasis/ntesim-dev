import type { ConfigState } from '../features/editor/useConfig';
import { SettingsDialog } from '../features/settings/SettingsDialog';
import { SearchDialog } from '../features/editor/SearchDialog';
import { LanguageReference } from '../features/editor/LanguageReference';
import { TeamListDialog } from '../features/team/TeamListDialog';
import type { TeamFilters } from '../domain/team-list';
export type StudioDialog =
  | { kind: 'scripts' | 'settings' | 'tools' | 'language' | 'teams' }
  | { kind: 'search'; category: string }
  | null;
export function StudioDialogs({
  dialog,
  setDialog,
  config: c,
  teamFilters,
  onTeamFilters,
  onTeamSelect,
  busy,
}: {
  dialog: StudioDialog;
  setDialog: (dialog: StudioDialog) => void;
  config: ConfigState;
  teamFilters: TeamFilters;
  onTeamFilters: (filters: TeamFilters) => void;
  onTeamSelect: (id: string) => void;
  busy: boolean;
}) {
  const close = () => setDialog(null);
  if (!dialog) return null;
  switch (dialog.kind) {
    case 'teams':
      return (
        <TeamListDialog
          filters={teamFilters}
          onFilters={onTeamFilters}
          onSelect={onTeamSelect}
          onClose={close}
          busy={busy}
        />
      );
    case 'settings':
      return c.options ? (
        <SettingsDialog options={c.options} onApply={c.changeOptions} onClose={close} />
      ) : null;
    case 'search':
      return <SearchDialog category={dialog.category} onClose={close} />;
    case 'scripts':
    case 'tools':
      return null;
    case 'language':
      return <LanguageReference onClose={close} />;
  }
}
