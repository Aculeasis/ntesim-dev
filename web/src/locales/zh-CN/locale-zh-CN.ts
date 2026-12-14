import type { LanguagePack } from '../../domain/locale';
import plurals from './plurals.json';
import reference from '../../../../docs/zh-CN.NTE_DSL.md';
import game from './game.json';
import messages from './messages.json';
import ui from './ui.json';
export default { game, messages, ui, plurals, reference } satisfies LanguagePack;
