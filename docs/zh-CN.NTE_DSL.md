# NTE DSL 参考手册

`.nte` 脚本定义队伍、装备、目标和战斗动作。每次试验都从相同的配置开始，随后根据该次试验的实时战斗状态执行操作循环。

<a id="quick-start"></a>
## 快速上手

将以下脚本粘贴到 Studio 中运行。真红的变轨技能一就绪就施放，冷却期间穿插普攻。

```nte
options duration=5 iteration=1;

shinku char lvl=80/80 awakening=0 talent=8;
shinku add stats atk%=0.2 cr%=0.3;
target hp=10000000 def=1080 resist%=0.2;
active shinku;

while .time < .duration {
    if .shinku.skill.ready { shinku skill; }
    else { shinku attack; }
}
```

设置 `duration=5` 后，战斗时间达到 5 秒时模拟就会结束，即使动作尚未完成。若想跑完一套固定操作，可将首行改为 `options stop=victory iteration=1;`，将循环替换为 `shinku attack:5;`。这样即使目标仍然存活，操作完成后也能结束模拟。

| 想要完成的操作 | 参考章节 |
| --- | --- |
| 设置模拟时长、试验次数或初始体力 | [选项](#options) |
| 配置装备或初始资源 | [角色与装备](#characters-and-equipment) · [附加属性](#additional-stats) |
| 比较属性搭配 | [双暴配比](#crit-balance) · [伤害公式](#damage-formula) |
| 添加木桩、受到的攻击或打断事件 | [目标](#targets) · [场景事件](#scenario-events) |
| 切换角色、瞄准、长按或闪避 | [操作循环](#rotation) · [动作参数](#action-parameters) |
| 安排下次输入时机或等待能量 | [计时与等待](#time-and-waiting) |
| 查看或修改战斗状态 | [实时字段](#live-fields) · [赋值语句](#set-statements) |
| 编写条件和循环 | [表达式与流程控制](#expressions-and-control-flow) |
| 试用队伍循环或查看语法 | [示例](#examples) · [语法](#grammar) |

<a id="script-structure"></a>
## 脚本结构

1. 开头写一条 `options` 语句。这里可以使用字面量和算术表达式，常量和实时字段要到后面才能使用。
2. 声明一至四名不同的角色、至少一个目标，并用 `active` 指定唯一的首发角色。请先声明角色，再为其添加装备或选中该角色。场景事件要写在所引用的角色和目标之后。
3. 编写操作循环。遇到第一个动作、等待、`let`、流程控制语句或实时字段赋值时，配置阶段结束。

在配置阶段用 `const` 定义数值，供后续声明和操作循环使用。完整脚本见[快速上手](#quick-start)和[示例](#examples)。

```nte
const extra_atk = 0.1;
mint char lvl=80/80 awakening=[1,3] talent=8;
mint add stats atk%=0.2+extra_atk;  # Adds 30% of base ATK
```

要为脚本命名，请在第一条语句之前单独写一行 `#@name="Mint"`。

<a id="names-and-values"></a>
### 名称与数值

- 声明、动作列表、赋值和独立调用均以 `;` 结尾。用 `{` 和 `}` 包住语句块。`#` 和 `//` 都表示行注释的开始。
- 名称区分大小写。脚本 ID 直接写出，无需引号，例如 `akane`、`fork_door` 和 `streetboxer`。可在 Studio 的代码片段选择器中查看每个角色、武器和套装的准确拼写。选择文本值时需要引号，例如 `sync="akane"`。
- 声明中的字段用空格分隔，方括号内用逗号分隔。同一条声明中的每个键只能出现一次。未知名称或重复的键会报错。
- 把 `%` 写在**键名**上，值用比例表示。`resist%=0.2` 将抗性设为 20%，`atk%=0.2` 增加基础攻击力的 20%，`atk=200` 则直接增加 200 点攻击力。
- 时间默认以秒为单位。`0.2`、`0.2s`、`200ms` 和 `200000us` 表示相同时长。换算后的微秒数必须为整数。
- 小数点前要有数字，例如 `0.5`。算术运算采用精确值，因此 `0.1+0.2 == 0.3` 成立。整数字段不接受带小数部分的结果。安全整数的绝对值最大为 9,007,199,254,740,991。

<a id="options"></a>
## 选项

```nte
options duration=120 iteration=1000 seed=42 input_delay=20ms swap_delay=60ms;
```

| 字段 | 默认值 | 含义 |
| --- | --- | --- |
| `strict` | `true` | 设为 `false` 时，[输入受阻会等待或跳过](#when-an-input-fails)。 |
| `stop` | `time` | 在 `time` 模式下，若[操作循环提前结束](#ending-a-run)时仍有目标存活，模拟会失败。设为 `victory` 则在击败所有目标或操作循环结束时停止。 |
| `duration` | `time` 模式必填 | 相对战斗时长，必须为正。击败所有目标可使模拟提前结束。 |
| `iteration` | `1000` | Studio 中的试验次数，必须为正整数。命令行的 `run-script` 命令使用脚本指定的种子运行一次试验。 |
| `seed` | `42` | 非负安全整数。首次试验使用此种子，之后每次加一。 |
| `puka` | 省略 | 全队的噗卡特训等级，取 0–20 的整数。`0` 时无加成。 |
| `workers` | 自动 | 新模拟中，Studio 在设为 `0` 时自动选择线程数，也可指定 `1` 至 `128` 个工作线程，含汇总线程。恢复模拟时只用一个线程。 |
| `input_delay` | `0` | 首次按键后，每次常规输入前的延迟，不能为负。 |
| `swap_delay` | `0` | 首次按键后，每次显式或隐式切换前的延迟，不能为负。 |

延迟的叠加方式和模拟结束条件见[计时与等待](#time-and-waiting)。

<a id="shared-stamina"></a>
### 共享体力

在同一条 `options` 语句中填写全部四个字段，即可在切换角色时共用同一条体力槽。消耗体力的闪避及其后续动作等需要这项配置。

```nte
options duration=10 iteration=1
    stamina_capacity=100 initial_stamina=80
    stamina_use_efficiency%=1 stamina_recovery_rate=10;
```

| 字段 | 取值 |
| --- | --- |
| `stamina_capacity` | 体力上限，必须为正。 |
| `initial_stamina` | 初始体力，从 0 到上限，含两端。 |
| `stamina_use_efficiency%` | 体力消耗倍率，必须为正。设为 `1` 时，冲刺消耗 15 点体力。 |
| `stamina_recovery_rate` | 世界时间每推进一秒恢复的体力。设为 0 停止恢复。 |

每次消耗体力后，恢复暂停 2 秒[世界时间](#combat-clocks)。切换角色时保留剩余体力和恢复计时。消耗体力的闪避有 0.9 秒的角色独立冷却。被拒绝的输入不会消耗体力或改变恢复计时。

<a id="characters-and-equipment"></a>
## 角色与装备

```nte
mint char lvl=80/80 awakening=[1,3] talent=8
    +params=[start_energy=0,start_hp%=0.75];
mint add weapon=fork_lingganzhongjiezhe refine=1 lvl=80/80;
mint add cartridge=firefliesandtheforest count=4;
mint add stats hp=5600 atk=420 cr%=0.28 cd%=1.16;
```

<a id="character-declaration"></a>
### 角色声明

每名角色都必须填写 `lvl`、`awakening` 和 `talent`。装备与附加属性可选。

| 字段 | 含义 |
| --- | --- |
| `lvl=80/80` | 当前等级和等级上限，组合必须符合养成阶段限制。 |
| `awakening=3` | 选择前 3 个觉醒效果。可填写 0 到 6 的觉醒等级。 |
| `awakening=[1,3]` | 也可直接列出效果编号。可按任意顺序选择 1 到 6，不能重复。`[]` 表示不选。 |
| `talent=8,8,8,6` | 依次填写普通攻击、变轨技能、极轨终结和援护技的等级（不含加成）。所有等级都必须符合角色当前养成阶段的限制。 |
| `talent=6` | 将四项等级都设为 6，等同于 `talent=6,6,6,6`。 |

`awakening=[1,3]` 表示觉醒等级为 2，解锁第 1 和第 3 个效果。共鸣加成按已选效果数量计算，分别在选满 3 个和 6 个时激活。填写技能等级时不要计入加成。

<a id="initial-parameters"></a>
### 初始参数

可选字段可以直接写在 `char` 所在行，也可以放入 `+params=[...]`。初始值先于进入战斗时的效果生效。预设资源不计作战斗中获得的资源。

| 字段 | 默认值 | 允许的值 |
| --- | --- | --- |
| `start_hp` | 全满 | 正整数，不能超过实际生命上限。 |
| `start_hp%` | 全满 | 大于 0 且不超过 1 的比例。与 `start_hp` 二选一。 |
| `start_energy` | 全满 | 从 0 到能量上限。除浔可填写小数外，其他角色须填写整数。真红的上限为 60，浔为 120。 |
| `start_cycle` | `0` | 异能环合值，取 0–100 的整数。 |

`start_hp%` 按计入装备和附加属性后的生命上限计算。模拟器只向下取整一次，结果为 0 时会报错。

| 角色 | 额外字段 | 取值与默认值 |
| --- | --- | --- |
| 阿德勒 | `start_karma` | 业，0–20 层，取整数，默认为 0。 |
| 明音凛 | `start_string_energy` | 弦能，0–30 点，取整数，默认为 0。选满 3 个效果激活共鸣后，入战时至少有 30 点。 |
| 黑羽 | `start_malice` | 恶意，0–60，默认为 0。黑羽存活时入战获得 20 点。 |
| 卡厄斯 | `start_crime` | 罪状，0–1000，默认为 0。 |
| 小吱 | `start_grains`、`start_loans` | 金谷存款和已借本金，初始均为 0。上限取决于等级和觉醒 1。 |
| 小吱 | `start_skill_stocks` | 技能次数，0–3 次，取整数，默认为 3。 |
| 达芙蒂尔 | `start_resonance` | 同振，0–2 点，取整数，默认为 0。不会解放左眼，也不会获得幻影移行。 |
| 埃德嘉 | `start_keys` | 真理之匙，0–3 把，取整数，默认为 0。 |
| 哈尼娅 | `start_plot` | 主角光环，0–4 点，觉醒 1 后上限为 6。取整数，默认为 0。 |
| 哈索尔 | `start_power` | 闪送之力，0–6 点，取整数，默认为 0。 |
| 伊洛伊 | `start_moon` | 臆想，0–100，默认为 0。觉醒 1 会在入战时补满至 100。 |
| 九原 | `start_bullets` | 玫约子弹，0–6 发，取整数，默认为 0。 |
| 安魂曲 | `technique` | 常规变轨技能可选 `morning`（默认）、`tomato`、`tome`、`swallow`、`arachne` 或 `rider`。 |
| 残虹 | `start_kindling` | 蓄焰，取 0 或 1，默认为 0。 |
| 「零」 | `gender` | `male`（默认）或 `female`，共用 ID `zero`。选择会影响整场战斗中普攻和援护技的命中情况及按键时机。 |

<a id="weapons-and-cartridges"></a>
### 武器与卡带

- `add weapon=...` 用于装备一把适配的武器。混频阶数须填写 `refine=1` 到 `refine=5`。可选字段 `lvl=current/cap` 默认为 `80/80`。
- 装备思考喵（`fork_mamen`）时，在武器声明中添加 `fons`。触发被动时该值必须是非负安全整数。零层请写 `fons=0`。
- `add cartridge=... count=...` 用于装备同一套装的 1–4 件卡带。只有已声明的两件套和四件套效果会自动生效。空幕和驱动块的属性请通过 `add stats` 添加。脚本不模拟布局和专精。

<a id="additional-stats"></a>
## 附加属性

用 `add stats` 填写空幕和驱动块的加成以及常驻战斗修正。模拟器已计入角色固有属性、武器属性和已声明的套装效果。数值必须非负，多行加成会累加。

房产加成等全队共享的常驻加成使用 `party add stats`。

```nte
party add stats cr%=0.04;  # Real estate: +4 percentage points of CRIT Rate
party add stats atk%=0.10 hp=500;
```

全队属性行支持与个人属性行相同的键和精确表达式，也可引用设置阶段已定义的常量。在设置阶段的任意位置都可以写入，放在角色声明前后均可。最终队伍中的每名角色无论在前台还是后台，每行加成都只生效一次，并与其他行、个人加成和噗卡特训加成叠加。初始生命值比例以叠加后的生命值上限为准。配装编辑器会单独计算全队加成，填写个人总值时请扣除这部分。

| 键 | 作用 |
| --- | --- |
| `hp`、`atk`、`def` | 固定数值。 |
| `hp%`、`atk%`、`def%` | 基础属性的加成比例。总值 = 基础值 ×（1 + 比例之和）+ 固定加成。 |
| `cr%`、`cd%` | 暴击率和暴击伤害加成。`cr%=0.3` 使暴击率增加 30 个百分点。 |
| `dmg%` | 通用伤害加成，适用于符合条件的物理伤害和心灵伤害。真实伤害不受影响。 |
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%`、`mental%` | 伤害类型匹配时，该加成与 `dmg%` 相加，包括延迟命中和后台命中。 |
| `ci`、`bi` | 环合强度和倾陷强度的固定值。`bi` 提高倾陷伤害，不影响削减的倾陷值。 |
| `ce%` | 充能效率，加到符合条件的回能倍率上。 |
| `heal%` | 治疗加成。每次治疗时读取治疗者的当前数值。 |
| `shield%` | 护盾生成加成。生成护盾时读取，已有护盾的容量保持不变。 |

<a id="combat-modifiers"></a>
### 战斗修正

| 键 | 作用 |
| --- | --- |
| `attack_dmg%` | 普通攻击伤害加成。判定以每次命中实际造成的伤害分类为准，与输入的指令无关。 |
| `skill_dmg%` | 变轨技能伤害加成。重击、下落攻击和援护技各自按实际伤害分类判定。 |
| `burst_dmg%` | 极轨终结伤害加成。由极轨终结产生的效果所造成的伤害不一定属于极轨终结伤害。 |
| `summon_dmg%` | 召唤物伤害加成。仅适用于明确标记为召唤物伤害的命中。后台伤害、延迟伤害或追加攻击本身不满足条件。 |
| `resist_pen%` | 通用抗性穿透，包括心灵伤害和普通物理伤害。 |
| `anima_pen%`、`chaos_pen%`、`cosmos_pen%`、`incantation_pen%`、`lakshana_pen%`、`psyche_pen%`、`mental_pen%` | 覆盖对应伤害类型的通用抗性穿透。省略该键时沿用 `resist_pen%`，显式设为 0 时则以 0 为准。 |

符合条件的加成在同一[伤害加成区间](#damage-factors)内相加。召唤物伤害加成可与普攻、变轨技能或极轨终结伤害加成叠加。抗性穿透也适用于反应和倾陷。

全队和个人的抗性穿透先各自按伤害类型处理覆盖，再将结果相加。例如，同时设置 `party add stats resist_pen%=0.10;` 和 `mint add stats resist_pen%=0.20 mental_pen%=0;` 时，薄荷的心灵抗性穿透为 10%，其他类型为 30%。个人值设为 0 仍会保留全队加成。

```nte
mint add stats burst_dmg%=0.30 resist_pen%=0.25 mental_pen%=0;
```

<a id="targets"></a>
## 目标

目标均为静止木桩，按声明顺序依次编号为 `t0`、`t1` 等。每个目标都必须填写 `hp` 和 `resist%`，并至少填写 `def` 和 `lvl` 中的一项。两项都填时，`def` 决定防御力，`lvl` 仍决定等级。

```nte
target hp=10000000 lvl=80 resist%=0.2 psyche%=0.1 mental%=0.3;
target hp=5000000 def=800 resist%=0 boss=true
    break_gauge=15 max_break_gauge=30 broken_duration=3s discord_fraction%=0.1;
```

| 字段 | 默认值 | 含义 |
| --- | --- | --- |
| `hp` | 必填 | 初始生命值，必须为正整数。 |
| `max_hp` | `hp` | 生命上限，必须为整数且不低于 `hp`。 |
| `def` | `600 + 6 × lvl` | 当前防御力，必须为非负整数。例如，`lvl=80` 时默认防御力为 1080。 |
| `base_def` | `def` | 基础防御力，必须为非负整数，用于按基础防御力计算的效果。 |
| `resist%` | 必填 | 通用抗性，以比例表示。 |
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%`、`mental%` | `resist%` | 覆盖对应伤害类型的通用抗性。 |
| `lvl` | `80` | 目标等级，取整数。按防御减免前的伤害计算受击时，等级必须为正。 |
| `original_atk` | 省略 | 初始攻击力，必须为非负整数。哈尼娅的黯星抽取效果用到该值时必填。 |
| `boss` | `false` | 对检查首领身份的效果，假定该目标为首领。 |
| `control_immune` | `boss` | 免疫控制，同时阻止依赖控制成功的效果。若要让首领可以被控制，请填 `boss=true control_immune=false`。 |

两个开关均填写 `true` 或 `false`。所有符合条件的目标都在范围内。实际命中对象由所选的[瞄准目标](#aim-and-switching)和各技能的目标数量上限决定。为目标设置攻击力不会自动安排其发动攻击。

<a id="break"></a>
### 倾陷

无倾陷条的木桩可省略倾陷字段。若要以满倾陷值开场，填写 `break_gauge` 和 `broken_duration` 即可，例如 `break_gauge=30 broken_duration=3s`。`max_break_gauge` 默认为 `break_gauge`。若开场时倾陷条未满或为空，请显式指定上限。倾陷值可用精确分数表示。上限和持续时间必须为正，当前倾陷值须在 0 到上限之间，含两端。

倾陷值归零时，全队造成倾陷伤害。倾陷状态本身不提供易伤。`broken_duration` 为恢复到初始上限所需的[世界时间](#combat-clocks)。若倾陷前上限减半，恢复时间也会减半。

若浊燃与黯星在可倾陷目标上触发失谐，须设置 `discord_fraction%`，取值大于 0 且不超过 1。每次触发按初始上限的指定比例扣减倾陷值，并计入目标受到的倾陷效率。效率正常、当前值为 15/30 时，`discord_fraction%=0.1` 会扣除 3，剩余 12。

<a id="scenario-events"></a>
## 场景事件

在配置阶段安排事件。事件可在操作循环等待或角色执行动作期间发生。时间不能为负，请先声明涉及的角色和目标。暂停规则见[战斗计时](#combat-clocks)。

<a id="scenario-damage-fixed-incoming-and-periodic-hurt-every"></a>
### 场景伤害（定时 `incoming` 与周期性 `hurt every`）

```nte
incoming mint at=250ms damage=500;
incoming mint at=1s damage=1000 source=t0 basis=before_defense;
hurt every interval=2s,3s amount=100,300 actor=active;
```

- `incoming` 会在 `at` 指定的时刻命中指定角色，即使角色已经切换。`at` 和 `damage` 均为必填项。同一时刻的定时攻击按声明顺序结算。
- 默认情况下（`basis=externally_mitigated`），`damage` 表示防御减免后的伤害。可用 `source=t0` 指定攻击来自哪个木桩。使用 `basis=before_defense` 时必须指定来源，模拟器会按来源等级与受击角色当前防御力计算伤害。
- `hurt every` 必须填写 `interval` 和 `amount`。每项可填单个数值，或用逗号分隔的上下限，含两端。首次攻击在一个间隔后发生，之后的间隔从上一次攻击起算。范围值使用本次试验的种子均匀采样，固定值不消耗随机数。
- 间隔必须为正，定时和周期性伤害量必须为非负安全整数。周期性伤害默认使用 `actor=active`，在伤害生效时确定受击者。使用 `actor=mint` 可固定受击者。

护盾和其他受击效果仍会影响实际损失的生命值。受到伤害不代表闪避或招架成功。

<a id="dummy-events-and-interruptions"></a>
### 木桩事件与打断

```nte
dummy t0 proximity at=100ms in_proximity=true;
dummy t0 attack_start at=500ms actor=hathor;
interrupt hathor at=1s;
combat hathor at=1500ms leaving=true;
```

| 声明 | 效果 |
| --- | --- |
| `dummy … proximity` | 为需要判断距离的效果设置是否靠近。填写 `in_proximity=true` 或 `false`。 |
| `dummy … attack_start` | 发出开始攻击指定 `actor` 的信号。伤害须另行安排。 |
| `interrupt name` | 在预定时间打断该角色。哪些待结算效果会保留取决于当前动作。 |
| `combat name` | 设为 `leaving=true` 退出战斗，设为 `leaving=false` 进入战斗。战斗状态与角色是否驻场无关。 |

以上四种声明都要填写 `at`。木桩默认为 `t0`。可把 ID 写在 `dummy` 之后，或写一次 `target=t1`。这些事件不模拟移动或敌方 AI。

<a id="rotation"></a>
## 操作循环

角色名只写一次，各次输入用逗号分隔。`:N` 只重复紧挨在前面的输入。请直接填写正整数，例如 `:3`。次数为变量时，使用 [`repeat n { mint attack; }`](#loops)。

```nte
mint attack:3, skill;
sakiri swap;
sakiri attack[target=t1]:2;
```

最后一行的两次攻击都瞄准第二个木桩。每次按键都会重新计算参数，并使用当时的连击段数、形态和资源。

<a id="actions"></a>
### 动作

| 输入 | 效果 |
| --- | --- |
| `attack` | 执行一次普通攻击或当前替代普攻的招式。 |
| `skill` | 施放当前变轨技能，含已获得的再次施放机会。 |
| `burst` | 施放当前极轨终结或终结一击。 |
| `swap` | 切换到指定角色。 |
| `special` | 阿德勒、曳尔沐、九原和娜娜莉切换瞄准状态。安魂曲造成伤害并在远程与近战形态之间切换。 |
| `arc` | 使用已支持的武器主动技能，例如静默庭园、日蚀、通行正义或黑之书。 |
| `dash` | 执行闪避。极限闪避或招架成功需要显式指定。 |
| `jump` | 角色当前状态允许时，跳跃或取消动作。 |
| `plunge` | 按指定的滞空时间和高度加成，在落地时发动攻击。 |

瞄准模式下，每次 `attack` 都会进行一次瞄准射击。再次输入 `special`、成功执行 `dash`、`skill`、`burst` 或离场都会结束瞄准。等待会保留瞄准状态。安魂曲以远程形态开局，切换角色时会保留已选形态。

娜娜莉可能在最后一发射出前退出瞄准。输入延迟为零时，`nanally special, attack:3, special;` 只能命中两发。要让三发全部命中，请用 `nanally special, attack:3; wait(0); nanally special;` 等最后一发射出再退出瞄准。

<a id="aim-and-switching"></a>
### 瞄准与切换

`active mint;` 指定薄荷首发，不触发切换。要求后台角色执行动作时，会先切换到该角色。显式写出 `swap` 就能先检查切换后的状态，再选择下一步动作。

- 角色离场后必须经过 900 毫秒的[绝对时间](#combat-clocks)才能再次入场。演出和时停都计入冷却。安魂曲还须等复制的变身结束。
- 显式和隐式切换都会在 `swap_delay` 结束后检查。严格模式下，过早返场或对当前驻场角色执行 `swap` 都会中止模拟。可用 `delay(...)` 调整时机，或用 `if !.mint.onfield { mint swap; }` 避免重复切换。
- 游戏中在动作动画期间切换角色可能自动触发普攻。模拟器会跳过这次普攻，需要时请写出 `daffodil swap, attack;`。

**目标选择。** 默认情况下，每次按键都会在输入延迟后按声明顺序选择第一个存活的木桩。重复输入时每次重新选择，已锁定目标的攻击仍保留原目标。

- `target=t1` 将本次输入锁定到第二个木桩。若它被击败，单体攻击可能落空。即使分支不会执行，ID 也必须存在。范围攻击仍可命中其他目标。
- `mint attack[target=t1];` 让攻击瞄准 `t1`。隐式切换仍使用默认目标。
- `mint swap[target=t1], attack[target=t1];` 让切换（包括援护技和[异能环合](#esper-cycle)）与攻击都瞄准 `t1`。

<a id="esper-cycle"></a>
### 异能环合

满足条件的切换会自动触发援护技，通常消耗**离场角色**的 100 点环合值。要测试开场切换到薄荷时的援护技，请给首发角色设置 `start_cycle=100`，切换前检查 `.mint.support.ready`。援护技命中所选木桩且木桩仍存活时触发环合。属性顺序不限。

| 属性组合 | 环合 |
| --- | --- |
| 光 + 灵 | 创生 |
| 灵 + 咒 | 覆纹 |
| 咒 + 暗 | 浊燃 |
| 暗 + 魂 | 黯星 |
| 魂 + 相 | 浸染 |
| 相 + 光 | 延滞 |

<a id="action-parameters"></a>
### 动作参数

参数写在动作名之后、重复次数之前，方括号内用逗号分隔。开关参数可填写 `true`、`false` 或计算结果恰好为 0 或 1 的表达式。可选开关默认关闭。每个动作只能使用该角色和招式支持的选项。

| 参数 | 用途 |
| --- | --- |
| `target=t1` | 用不带引号的木桩 ID 指定[瞄准目标](#aim-and-switching)。 |
| `after=300ms` | 将[精确按键](#exact-presses)定在上次玩家按键的 300 毫秒后。 |
| `hold=200ms` | 按住指定时长，时长不能为负。实际招式、消耗和时序由角色决定。 |
| `moving=true` | 显式指定长按时同时移动，例如白藏闪避后的长按攻击。 |
| `approach=true` | 用接近目标的动作替代薄荷的第一段普攻，随后进入第二段。 |
| `stocks=3` | 为小吱的长按变轨技能预留已有的 2 或 3 次技能次数，默认为 2。 |
| `sync="akane"` | 为灵可的变轨技能或极轨终结选择搭档或指定队友顺序。 |
| `airtime=500ms` | 从 `plunge` 到落地的时间，必须为正。 |
| `height_bonus%=0.5` | 0 到 1 之间的比例。`plunge` 必填，哈索尔的下落路线可选。 |
| `launchable=false`、`landing=3s` | 哈索尔长按 `attack` 或显式长按 `swap` 时须同时提供这两项。落地时间从该次输入起算，必须为正。 |
| `back=true` | 执行 `dash` 时向后闪避，默认向前。 |
| `critical=true` | 假定本次 `dash` 成功触发极限闪避。 |
| `parry=true` | 假定符合条件的闪避或入场成功触发招架。 |

<a id="holds-and-character-choices"></a>
### 长按与角色特性

普通按键请省略 `hold`。显式填写 `hold=0` 可能选中不同的招式。下次按键时机取决于长按时长和招式的[输入窗口](#input-windows)。

| 角色 | 示例与规则 |
| --- | --- |
| 白藏 | 闪避后用 `attack[hold=200ms,moving=true]` 选择纵向派生。 |
| 卡厄斯 | 使用 `attack[hold=1s]` 可直接发动裁断。更短且大于零的长按需要有效的连击或衔接窗口。 |
| 小吱 | `attack` 是普攻，`attack[hold=0]` 是点按荒谷，`attack[hold=200ms]` 可从普攻衔接长按荒谷。`skill[hold=10s,stocks=3]` 为满仓预留第三次技能次数。 |
| 达芙蒂尔 | 即使使用 `attack[hold=0]` 也会选择长按普攻。前闪可暂时中断普攻，后闪则会取消普攻。 |
| Exe | 在普攻的长按窗口中执行 `attack[hold=50ms]` 可触发纵深侵入。 |
| 哈尼娅 | `attack[hold=200ms]` 会使用超异科魔法炮。更短的长按按点按处理。 |
| 哈索尔 | `attack[hold=1.5s,launchable=false,landing=3s,height_bonus%=0.5]` 选择下落路线。须显式配置体力。 |
| 伊洛伊 | `skill[hold=400ms]` 触发「退行」。梦境外，若「臆想」不足以发动「白日梦」，`attack[hold=2s]` 会改为普攻第一段。 |
| 薄荷 | `attack[hold=3s]` 需要配置[共享体力](#shared-stamina)。体力不足以支付下一击时，旋转攻击会提前结束。 |
| 娜娜莉 | 非瞄准状态下，一次 `attack[hold=3s]` 包含起手攻击及长按期间进入的各段重击。 |
| 妮夏 | 「逸散思绪」达到 100 点时，用 `nitsa skill:4, attack[hold=300ms];` 打完「显现惧形」的三段攻击后接「将军」。 |
| 残虹 | `zankou attack[hold=200ms], skill;` 请求从现实形态强化入场。两种极轨终结均使用 `burst`。 |

灵可的变轨技能可选择一名队友或 `"xiaozhen"`。默认选择第一名队友，单人时选择小贞。极轨终结默认按队伍顺序选择。可依次指定至多三名不同的队友，或使用 `sync=""` 跳过选择。

```nte
linko skill[sync="akane"];
linko burst[sync="akane,elyms,blackbird"];
```

<a id="dodges-and-counters"></a>
### 闪避与反击

消耗体力或指定方向的闪避需要配置[共享体力](#shared-stamina)。`critical` 和 `parry` 分别表示两种独立的成功判定。两者都不能绕过消耗、冷却或输入时机限制。

- `nanally dash[critical=true], attack;` 先执行消耗体力的闪避，再发动极限反击。等待会保留反击机会，执行其他动作或离场则会清除机会。薄荷和 Exe 也用后续的 `attack` 触发各自的反击。
- `dash[parry=true]` 要求黑羽、哈索尔、哈尼娅、薄荷或 Exe 执行消耗体力的闪避。每名角色按自身机制响应。
- `daffodil swap[parry=true];` 要求从其他角色切换到达芙蒂尔，且至少有一次可用的幻影移行。

没有独立的 `qte`、`riposte` 或 `parry` 命令。

<a id="jumps-and-plunges"></a>
### 跳跃与下落攻击

```nte
mint jump, plunge[airtime=500ms,height_bonus%=0.5];
```

灵可、薄荷、残虹和「零」每次都要先成功执行一次新的 `jump` 才能使用 `plunge`。薄荷必须落地或被打断后才能再次执行地面动作。她的下落攻击可选参数 `hold` 从输入下落攻击时开始计时，按住到落地后才能衔接长按动作。

其他支持下落攻击的角色可用 `airtime` 直接指定从空中开始。哈索尔需要配置体力。九原、安魂曲、早雾、真红和翳没有下落攻击输入。

是否支持跳跃与是否支持下落攻击相互独立。阿德勒、海月、九原、安魂曲、早雾、真红和翳没有 `jump` 输入。部分角色仅能在动作的取消窗口内跳跃。

<a id="input-windows"></a>
### 输入窗口

模拟器会根据闪避方向和长按时长，选择最早可用的衔接时机。例如，`blackbird attack, attack[hold=200ms];` 会衔接长按攻击。设置 `technique=rider` 后，`lacrimosa skill, attack;` 会将后续砸击加入队列。

自动选择攻击、变轨技能和极轨终结的输入时机时，模拟器会保留当前动画尚未结算的直接命中和效果，结算后可以跳过后摇。独立飞行的弹道、场地效果和持续伤害各自计时。跳跃和闪避可能打断后续命中。若角色没有切换限制，常规点按的变轨技能可在[切换](#aim-and-switching)后继续在后台生效。

若 `if` 或 `while` 直接决定下一次输入，衔接窗口一开启就能判断条件。期间的命中可能改变选择。等待、声明变量、赋值、写入实时字段或单独读取字段都会让当前动作正常结束。用 `wait(0);` 可等到后摇结束而不额外停顿。未定义的衔接也会等待动作正常结束。

<a id="exact-presses"></a>
#### 精确按键

`after` 从上一次玩家按键起按[绝对时间](#combat-clocks)计时。若下一次输入可以立即确定，其参数会在上次按键时求值。长按动作进入后续阶段时，计时起点和参数值保持不变。

| 操作循环 | 结果 |
| --- | --- |
| `nanally skill, burst;` | 等变轨技能的命中和效果结算后再使用极轨终结。 |
| `nanally skill, burst[after=0ms];` | 在同一时刻先处理已到期的事件，再尝试使用极轨终结。 |
| `nanally skill, burst[after=300ms];` | 在按下变轨技能恰好 300 毫秒后尝试使用极轨终结。 |
| `nanally skill; delay(300ms); nanally burst;` | 在自动衔接时机的基础上再延迟 300 毫秒。 |
| `nanally skill; wait(0); nanally burst;` | 等待变轨技能的常规后摇结束。 |

就绪的极轨终结可以打断同一角色的攻击或变轨技能，包括曳尔沐的第二、三段变轨技能。被打断的动画中尚未发生的命中和效果会取消，已有的消耗和伤害保留。若指定时刻仍无法输入，即使设置了 `strict=false`，模拟也会报错中止。

间隔必须非负，精度可达微秒。精确按键会取代该次输入的 `input_delay` 或 `swap_delay`。若角色在后台，间隔应用于隐式切换，后续技能按常规时序执行。精确按键必须有前一次按键作为起点，指定时刻不能早于当前时间，也不能对同一按键同时使用 `delay()`。

<a id="when-an-input-fails"></a>
### 输入失败时

模拟器在切换、延迟和同一时刻的事件处理完毕后检查每次按键。默认的**严格模式**在首次输入受阻时停止。若两种计时不同，报错会显示两种按键时间，并根据情况列出剩余冷却、剩余后摇或资源缺口。可以[检查就绪状态](#live-fields)来选择其他动作，或[等待](#delays-and-waits)后再试。

要启用**宽松模式**，请在 `options` 中添加 `strict=false`，或在 Studio 的**动作受阻时**选项中选择**宽松**。输入受阻时，模拟器会记录警告并等待或跳过。

| 受阻原因 | 宽松模式下的处理 |
| --- | --- |
| 冷却、后摇、限时切换限制或次数定时恢复 | 等待限制解除，再次检查输入。 |
| 体力或能量不足 | 若自然恢复或待处理事件能补足消耗，则等待，否则跳过。 |
| 重复切换、使用权限过期或招式无已知恢复途径 | 跳过输入，保留已经完成的切换。 |

等待重试时战斗事件照常进行，输入延迟只应用一次。跳过的输入不消耗资源。请确保即使所有输入都被跳过，循环仍能推进时间。

[精确按键](#exact-presses)、不支持的动作、无效参数、执行上限和[循环提前结束](#ending-a-run)在两种模式下遵循相同规则。失败或未完成的试验不能用于有效比较。

<a id="time-and-waiting"></a>
## 计时与等待

<a id="combat-clocks"></a>
### 战斗计时

**相对时间**在常规极轨终结演出和浔的时停期间暂停。常规冷却、体力恢复等**世界计时器**也会随之暂停。**绝对时间**始终前进。命中可能让角色动画短暂减速，此时 `.time` 和世界计时器仍会推进。

| 输入或数值 | 计时基准 | 暂停期间的行为 |
| --- | --- | --- |
| `.time`、`duration`（`stop=time` 模式） | 相对时间 | 已用时间和时限进度同时冻结。 |
| `wait`、`wait_until`、`after`、输入延迟、角色返场冷却 | 绝对时间 | 时间继续流逝。 |
| `incoming`、`hurt every`、`dummy` | 世界时间 | 保留剩余延迟，直到世界恢复运行。 |
| `interrupt`、`combat` | 绝对时间 | 事件仍按预定时间发生。 |
| `.duration`（`stop=victory` 模式） | 绝对时间 | 即使填写了 `duration`，返回的仍是独立的安全时限。 |

例如，经过一段两秒的演出后，`wait_until(10s);` 可能在 `.time` 为八秒时就结束。根据战斗进度做判断时请使用 `.time`。Studio 默认按相对时间计算 DPS。要把暂停时段计入 DPS，请在结果中选择“绝对时间”。

回放中的「相对时间」会跳过暂停时段，但仍统计全部命中。选择「绝对时间」可观看暂停期间的命中。

<a id="delays-and-waits"></a>
### 延迟与等待

| 语句 | 使用场景 |
| --- | --- |
| `delay(20ms);` | 在自动衔接时刻的 20 毫秒后按下下一个键。此时前一个动作可能仍在进行。 |
| `wait(0.5);` | 让当前动作正常结束，再等待半秒。 |
| `wait_until(10s);` | 等到绝对时间达到 10 秒。若已超过该时刻，立即继续。 |
| `wait_for_energy(60);` | 等待当前驻场角色的能量达到至少 60 点。阈值须为 0 到该角色能量上限之间的整数。 |

`wait_for_energy` 计入自然恢复和其他能量获取。能量足够后，下一步动作仍可能受冷却限制。若在时限内无法达到阈值，本次试验视为未完成。完整示例见[等待能量并切换角色](#wait-for-energy-and-switch)。

**输入延迟与等待。** 下例中 `delay` 将第二次攻击推迟 20 毫秒。`wait` 等这次攻击结束后再额外等待 500 毫秒。

```nte
mint attack;
delay(20ms);
mint attack;
wait(500ms);
mint attack;
wait_until(5s);
```

多个局部延迟会相加，且必须紧接着写出对应的输入。首次按键只受局部延迟影响。后续自动衔接的按键还会应用 `input_delay` 或 `swap_delay`，包括 `attack:3` 中的重复按键。

例如，设置 `swap_delay=60ms input_delay=20ms` 后，若薄荷在后台且此前已有按键，执行 `mint skill;` 会在切换前增加 60 毫秒延迟，并在施放变轨技能前增加 20 毫秒延迟。若在这条语句前写 `delay(30ms);`，切换前还会再延迟 30 毫秒。两次按键前的冷却、资源和待结算命中都可能发生变化。

<a id="ending-a-run"></a>
### 模拟结束条件

两种模式下，击败所有目标都会结束模拟。若仍有目标存活，结束时机取决于停止模式。

- **`stop=time`**（默认）在相对时间达到 `duration` 时结束，即使动作或等待尚未完成。输入提前耗尽会报错。要让延迟效果结算至时限，可在末尾添加 `while .time < .duration { wait(.duration - .time); }`。循环会补足按绝对时间等待期间发生的暂停。
- **`stop=victory`** 在操作循环结束时正常结束，即使指定了 `duration` 也是如此。效果可结算到最后一个动作的后摇结束。添加 `wait(2s);` 可再计入两秒内的延迟命中。

两种模式都有绝对时间安全上限，默认为 3,600 秒。暂停时段也计入上限。达到此上限而中止的试验视为未完成。

<a id="live-fields"></a>
## 实时字段

读取字段时在开头加点号。每次读取都返回当前时刻已到期事件结算后的状态。读取不会改变状态，也不消耗随机数。逻辑字段返回 1 或 0。冷却和计时器均以秒为单位。

<a id="global-fields"></a>
### 全局字段

| 字段 | 取值 |
| --- | --- |
| `.time` | 已过去的相对战斗秒数。 |
| `.duration` | 时间模式下为相对时限，胜利模式下为绝对安全时限。 |
| `.target.hp` | 始终返回 `t0` 的当前生命值，即使动作瞄准的是其他木桩。 |
| `.actor.energy` | 驻场角色的能量，浔的能量可含小数部分。 |
| `.team.stamina`、`.team.staminamax` | 当前体力和体力上限。两者都需要完整的[体力配置](#shared-stamina)。 |

<a id="character-fields"></a>
### 角色字段

将 `name` 换成角色 ID，例如 `.mint.skill.ready`。角色在后台时也可读取其状态。

| 字段 | 取值 |
| --- | --- |
| `.name.onfield` | 该角色当前是否驻场。 |
| `.name.hp`、`.name.hpmax`、`.name.hpratio` | 当前生命值、实际生命上限以及当前生命值占上限的比例。 |
| `.name.energy`、`.name.energymax` | 当前能量与上限。真红对应桀骜斗志，浔对应非闭合时计。 |
| `.name.skill.ready`、`.name.burst.ready` | 当前点按招式的冷却、资源和形态条件是否满足。长按可能需要额外的技能次数。 |
| `.name.skill.cd`、`.name.burst.cd` | 所选招式变体的冷却或限时锁定结束前的剩余秒数。可用次数耗尽时包含下次补充所需的时间。即使为零，也可能仍未满足资源或形态要求。 |
| `.name.support.ready` | 下次合法切换时，能否对第一个存活的木桩发动援护技。指定目标的切换会检查其指定目标。 |
| `.name.arc.ready` | 下次武器主动技能是否就绪。装备没有受支持的调弧时返回 0。 |
| `.name.normal` | 下一次普攻的段数，新一轮连击从 1 开始。具体顺序取决于当前形态。 |
| `.name.res.cycle` | 异能环合值的整数部分。 |

就绪状态可用于选择输入。切换、后摇窗口或实际按键前的状态变化仍可能使输入无法执行。例如，后台角色的变轨技能已就绪，并不保证能立即切换到该角色。

<a id="character-specific-fields"></a>
### 角色专属字段

将字段格式接在角色 ID 之后。以明音凛为例，`.akane.res.string` 返回弦能点数，`.akane.cadenza.active` 检查状态，`.akane.mods.cadenza` 返回剩余时间。限时效果不存在或已过期时返回 0。读取未知字段会报错。

| 角色 | `.res.<resource>` | `.<state>.active` | `.mods.<timer>` |
| --- | --- | --- | --- |
| 阿德勒 | `karma` | `aiming`, `blessing` | `blessing` |
| 明音凛（`akane`） | `string` | `overtone`, `reverb`, `cadenza`, `anthem`, `perfect_pitch`, `a1`, `a4`, `r6` | `overtone`, `reverb`, `cadenza`, `anthem`, `a1`, `a4`, `r6` |
| 海月 | `crescendo` | `cadenza`, `crescendo` | `cadenza`, `crescendo` |
| 白藏 | `words` | `domain` | `domain` |
| 黑羽 | `malice` | `transformed`, `out_of_combat` | `skill_permission` |
| 卡厄斯 | `crime` | `dread_echo` | — |
| 小吱 | `grains`, `loans`, `skill_stocks` | `debt`, `surplus`, `market`, `hoarding`, `out_of_combat` | `market` |
| 达芙蒂尔 | `resonance`, `phantom_steps` | `eyes`, `phantom_handle` | `eyes`, `phantom_handle` |
| 埃德嘉 | `keys` | `finnegans_wake`, `out_of_combat` | `finnegans_wake` |
| 曳尔沐 | `connection`, `optical_illusion`, `consumed_stacks`, `on_the_line` | `aiming`, `power_e1`, `power_e2` | — |
| Exe | `frames`, `rating`, `echoes` | `shader_compile` | `shader_compile` |
| 法帝娅 | — | `lilith`, `out_of_combat` | `lilith` |
| 哈尼娅 | `plot`, `harmony` | `hootie`, `paranormal_ace`, `symphony_token`, `out_of_combat` | `hootie`, `paranormal_ace`, `symphony_token` |
| 哈索尔 | `power` | `emergency_delivery`, `out_of_combat` | — |
| 浔 | — | `rewind`, `time_stop` | `momentary_gaze` |
| 伊洛伊 | `moon` | `dream`, `ivory_dream`, `horn_dream` | `dream` |
| 九原 | `bullets` | `aiming` | — |
| 安魂曲 | — | `ranged`, `melee` | — |
| 灵可 | `modulation` | `oversync`, `xiaozhen` | `oversync` |
| 薄荷 | — | `riposte_guard`, `attendance`, `crit_damage` | `riposte_guard`, `attendance`, `crit_damage` |
| 娜娜莉 | — | `aiming`, `authority`, `underboss` | `authority`, `underboss` |
| 妮夏 | `scattered_thoughts`, `condensed_emotion`, `reforged_self`, `renewed_resolve` | `hyperempathy` | — |
| 早雾 | — | `defeat_bonus`, `team_atk` | `defeat_bonus`, `team_atk` |
| 真红 | `fading_reason`, `crimson_judgment`, `menacing_gaze` | `menacing_gaze`, `surging_crimson` | `surging_crimson` |
| 翳 | — | `gnaw` | `gnaw` |
| 残虹 | `kindling` | `reality`, `illusion`, `enhanced_entry`, `enhanced_soulcross`, `bloodfeast`, `free_inferno`, `hunt`, `delusion`, `scorch_enhancement` | `illusion`, `free_inferno`, `hunt`, `delusion`, `scorch_enhancement` |
| 「零」 | — | `support_atk` | `support_atk` |

- 曳尔沐的 `connection` 用 0、1、2 分别表示弱、中等、强信号。`optical_illusion` 和 `consumed_stacks` 范围为 0–4，`on_the_line` 范围为 0–6。
- Exe 的 `frames` 和 `rating` 返回精确点数。`echoes` 统计当前存在的数字残像。
- 浔的太刀终结一击是第 6 段普攻。每次按键之间检查 `.hotori.time_stop.active`，以免在时停结束后继续连击。严格模式下，在禁止切换时尝试切换会立即失败。
- `.mint.riposte_guard.active` 跟踪变轨技能重置计时，与能否发动极限反击相互独立。
- `out_of_combat` 跟踪进出战斗的状态，独立于 `onfield`。
- 对于永久效果，例如残虹觉醒 1 的「狩」，请通过状态标志判断是否生效。

<a id="set-statements"></a>
## 赋值语句

使用 `set` 时，目标路径开头不加点号。仅下表中的路径允许写入。如需指定初始值，优先使用[初始参数](#initial-parameters)。

| 语句 | 效果与限制 |
| --- | --- |
| `set lacrimosa.params.technique = rider;` | 在声明安魂曲之后、操作循环开始之前，更改她的技能招式。 |
| `set shinku.res.cycle = 100;` | 将指定队员的环合值设为 0–100 的整数。可对后台角色使用，并会清除累积的小数余量。 |
| `set shinku.res.menacing_gaze = 8;` | 设置 0–8 层，觉醒 4 后最多 16 层。层数必须为整数。后台写入需要觉醒 3。 |
| `set target.t1.break_gauge = 5.5;` | 降低或保持目标当前的倾陷值。目标须存活、未处于倾陷状态且具备完整的[倾陷配置](#break)。 |
| `set target.t1.break_gauge = 0;` | 触发倾陷，包括正常的队伍贡献结算和后续韧性恢复。 |

实时写入在当前时刻已安排的事件结算后执行。手动修改倾陷值不受倾陷效率影响，倾陷值削减量不计入任何角色的贡献。待结算的攻击保持不变。

```nte
set shinku.res.cycle = min(100, .shinku.res.cycle + 25);
if .shinku.res.cycle == 100 { shinku attack; }
```

<a id="expressions-and-control-flow"></a>
## 表达式与流程控制

<a id="variables-and-operators"></a>
### 变量与运算符

可重新赋值的数值用 `let` 声明，常量用 `const`。两者都只在声明时求值一次。例如 `let start = .time;` 会保存当前时间。操作循环开始前的顶层 `const` 属于配置阶段，不能读取实时字段。

每个语句块都有独立的作用域。赋值会更新最近一层的同名变量。在同一作用域内重复声明或给常量赋值都会报错。

```nte
let next_skill = .time;
repeat 3 {
    if .time >= next_skill && .mint.skill.ready {
        mint skill;
        next_skill = .time + 5s;
    }
    mint attack:3;
}
```

运算符优先级从高到低依次为一元 `+`、`-`、`!`，然后是 `* / %`、`+ -`、`< <= > >=`、`== !=`、`&&` 和 `||`。同级二元运算符从左向右结合。可用括号改变结合顺序。除数或取余运算的模数为零时会报错。

0 表示假。比较和逻辑运算的结果为 0 或 1。对于 `&&` 和 `||`，若左侧已决定结果，则跳过右侧。条件和开关字段可以使用布尔字面量。数值变量和算术运算必须使用数字。

| 函数 | 结果 |
| --- | --- |
| `min(a, b, ...)`、`max(a, b, ...)` | 返回一个或多个数中的最小值或最大值。 |
| `clamp(x, low, high)` | 将 `x` 限制在包含两端的区间内。要求 `low <= high`。 |
| `abs(x)` | 绝对值。 |
| `floor(x)`、`ceil(x)` | 分别向下、向上取整。 |

<a id="conditions"></a>
### 条件

使用 `if`，可按需添加 `else if` 分支和结尾的 `else`。仅执行第一个满足条件的分支。下面的示例优先施放极轨终结，其次是变轨技能，最后是普通攻击。

```nte
if .mint.burst.ready { mint burst; }
else if .mint.skill.ready { mint skill; }
else { mint attack; }
```

<a id="loops"></a>
### 循环

| 写法 | 行为 |
| --- | --- |
| `repeat 3 { mint attack; }` | 仅计算一次重复次数，结果必须是非负整数。 |
| `while .time < .duration { mint attack; }` | 每轮开始前判断条件。与 `stop=time` 配合使用。 |
| `for i in 0..3 { mint attack; }` | 依次取 0、1、2。使用 `1..=3` 可包含 3。 |
| `for let i=0; i<3; i=i+1 { mint attack; }` | 初始化一次，每轮开始前判断条件，执行完循环体后更新。 |

区间边界为有符号安全整数，在引入只读计数器之前只计算一次。步长始终为 1。若起点大于终点，则区间为空。

`break` 退出最内层循环。`continue` 跳到下一轮，在三段式 `for` 循环中仍会执行更新。战斗状态会延续到下一轮。请确保 `while` 循环的每条执行路径都能推动循环进展。只读取字段的循环无法推进战斗时间。

<a id="examples"></a>
## 示例

<a id="wait-for-energy-and-switch"></a>
### 等待能量并切换角色

浔开局离施放极轨终结还差一点能量。这个完整脚本会等待被动回能，且只在时停期间输入太刀攻击。两名角色均未穿戴装备。

```nte
options stop=victory iteration=1;
hotori char lvl=80/80 awakening=0 talent=8 start_energy=119;
mint char lvl=80/80 awakening=0 talent=8;
target hp=10000000 def=1080 resist%=0.2;
active hotori;

wait_for_energy(.hotori.energymax);
hotori burst;
while .hotori.time_stop.active {
    hotori attack;
}
mint swap, skill, attack:3;
```

<a id="damage-formula"></a>
## 伤害公式

模拟器对每个目标的每次命中单独计算直接伤害 `D`。

```math
D = B × M × C × F × R × S × Z × X
```

<a id="damage-factors"></a>
### 伤害乘区

百分比用小数表示。`Σ` 表示所有适用数值之和。未生效的乘数取 1。

| 符号 | 取值 |
| --- | --- |
| `B` · 基础伤害 | `Σ(属性值 × 倍率) + 固定伤害加值`。招式有独立基础值时使用该值。 |
| `ATK` · 攻击力 | `(角色基础攻击力 + 武器基础攻击力) × (1 + Σatk%) + Σ攻击力固定加值`。 |
| `M` · 伤害加成 | `1 + 通用加成 + 对应伤害类型加成 + 本次命中的伤害分类加成 + 召唤物加成 + 其他加成 − 伤害降低`。只计入满足条件的加成。例如，通用 20%、属性 30%、变轨技能 40%、召唤物 15% 对归类为变轨技能伤害的召唤物命中合计为 `2.05 倍`。 |
| `C` · 暴击 | `1` 或 `1 + CD`，其中 `CD` 为暴击伤害加成。平均倍率见[双暴配比](#crit-balance)。 |
| `F` · 防御 | `A / (A + 有效防御力)`，其中 `A = 600 + 6 × 攻击者等级`。 |
| 有效防御力 | `max(0, def − base_def × Σ防御降低比例) × (1 − min(1, Σ防御无视比例))`。 |
| `R` · 抗性 | `r = 对应抗性 − 抗性降低 − 抗性无视 − 脚本设定的抗性穿透`。`r ≥ 0` 时取 `max(0, 1 − r)`，`r < 0` 时取 `1 − r / (1 − r)`。 |
| `S` · 浸染 | 对符合条件的魂、相属性命中，取 `浸染基础倍率 × E`。基础倍率默认为 `1.2`。浸染和覆纹都使用伤害来源角色的实时环合强度（`CI`），`E = 1 + 0.2 × CI / (CI + 180)`。 |
| `Z` · 最终伤害 | `1 + Σ最终伤害加成`。 |
| `X` · 特殊效果 | 本次命中适用的各独立倍率之积。 |

**心灵伤害**取 `F = 1`，使用心灵抗性。**真实伤害**按 `D = B × X` 计算。

**[异能环合](#esper-cycle)和[倾陷](#break)** 使用单独的公式。`L` 为伤害来源的等级，`Q = 1 + CI / 600`，`BI` 为倾陷强度。

| 来源 | 取整前的伤害 |
| --- | --- |
| 创生 | `创生基础值(L) × Q × F × R`。复制的攻击有独立基础值。 |
| 浊燃每跳 | `浊燃基础值(L) × Q × 层数 × C × F × R × Z`，暴击率为 50%，无视防御为 0。 |
| 黯星 | `黯星基础值(L) × Q × R`，使用心灵抗性。 |
| 覆纹追加攻击 | `触发攻击造成的实际生命损失 × (覆纹基础倍率 × E − 1) × (1 + 追加攻击加成)`。基础倍率默认为 `1.2`。 |
| 倾陷（每名角色） | `倾陷基础值(L) × (1 + BI / 300 + 倾陷伤害加成) × (初始 max_break_gauge / 3) × F × R × X` |

**总伤害** = 对所有目标求 `Σ 四舍五入(单次命中伤害)`。每次命中单独取整，计入超出目标剩余生命值的伤害。

**DPS** = `总伤害 / 经过的秒数`，按所选的[战斗计时](#combat-clocks)计算。

<a id="crit-balance"></a>
### 双暴配比

**双暴分**相同（`CV = 2 × 暴击率 + 暴击伤害`，按百分点计算）时，在暴击率达到 100% 前，建议将**暴击率与暴击伤害按 1:2 分配**。比较时看主力攻击命中时包含增益的总属性，`add stats` 中只填额外加成。

使用角色暴击率的攻击，平均倍率为 `1 + min(CR, 1) × CD`。暴击率（`CR`）和暴击伤害加成（`CD`）均以小数代入。

| 暴击率 | 暴击伤害 | CV | 平均伤害倍率 |
| --- | --- | --- | --- |
| 25% | 250% | 300 | `1 + 0.25 × 2.50 = 1.625 倍` |
| 75% | 150% | 300 | `1 + 0.75 × 1.50 = 2.125 倍` |

若乘以暴击倍率前单次伤害为 1,000，两套配装的平均伤害分别为 **1,625** 和 **2,125**。同为 300 CV，双暴更均衡的配装让这类攻击的平均伤害**提高 30.77%**。队伍 DPS 的提升幅度取决于这类攻击的伤害占比。

<a id="grammar"></a>
## 语法

以下 EBNF 描述语句结构。可用字段及其组合见上表。引号内为字面内容，方括号表示可选部分，花括号表示重复。

```ebnf
script       = options { declaration | constant | technique } { statement } ;
options      = "options" pair { pair } ";" ;
declaration  = character | weapon | cartridge | stats | party_stats | target | active
             | hurt | incoming | dummy | interrupt | combat ;
character    = name "char" character_field { character_field } ";" ;
character_field = "lvl" "=" level | "awakening" "=" awakening
               | "talent" "=" talents
               | "+" "params" "=" "[" [ pairs ] "]" | pair ;
technique    = "set" "lacrimosa.params.technique" "=" ( name | string_literal ) ";" ;
awakening    = integer | "[" [ integer { "," integer } [ "," ] ] "]" ;
weapon       = name "add" "weapon" "=" name weapon_field { weapon_field } ";" ;
weapon_field = "refine" "=" integer | "lvl" "=" level | "fons" "=" expression ;
cartridge    = name "add" "cartridge" "=" name "count" "=" integer ";" ;
stats        = name "add" "stats" pair { pair } ";" ;
party_stats  = "party" "add" "stats" pair { pair } ";" ;
target       = "target" pair { pair } ";" ;
active       = "active" name ";" ;
hurt         = "hurt" "every" hurt_pair { hurt_pair } ";" ;
incoming     = "incoming" name pair { pair } ";" ;
dummy        = "dummy" [ target_id ] ( "attack_start" | "proximity" )
               pair { pair } ";" ;
target_id    = "t" integer ;
interrupt    = "interrupt" name pair { pair } ";" ;
combat       = "combat" name pair { pair } ";" ;
pair         = key "=" expression ;
pairs        = pair { "," pair } [ "," ] ;
hurt_pair    = key "=" expression [ "," expression ] ;
key          = identifier [ "%" ] ;
level        = integer "/" integer ;
talents      = expression [ "," expression "," expression "," expression ] ;
boolean      = "true" | "false" ;
statement    = action_list | variable | constant | assignment | setter | expression ";"
             | conditional | while_loop | for_loop | repeat_loop
             | "break" ";" | "continue" ";" ;
action_list  = name action { "," action } ";" ;
action       = ( "attack" | "skill" | "burst" | "swap" | "special"
               | "dash" | "arc" | "plunge" | "jump" )
               [ "[" [ pairs ] "]" ] [ ":" integer ] ;
variable     = "let" identifier "=" expression ";" ;
constant     = "const" identifier "=" expression ";" ;
assignment   = identifier "=" expression ";" ;
setter       = "set" ( name ".res.cycle" | "shinku.res.menacing_gaze"
               | "target." target_id ".break_gauge" ) "=" expression ";" ;
block        = "{" { statement } "}" ;
conditional  = "if" expression block { "else" "if" expression block } [ "else" block ] ;
while_loop   = "while" expression block ;
for_loop     = "for" "let" identifier "=" expression ";" expression ";"
               identifier "=" expression block
             | "for" identifier "in" expression ( ".." | "..=" ) expression block ;
repeat_loop  = "repeat" expression block ;
expression   = logical_or ;
logical_or   = logical_and { "||" logical_and } ;
logical_and  = equality { "&&" equality } ;
equality     = comparison { ( "==" | "!=" ) comparison } ;
comparison   = sum { ( "<" | "<=" | ">" | ">=" ) sum } ;
sum          = product { ( "+" | "-" ) product } ;
product      = unary { ( "*" | "/" | "%" ) unary } ;
unary        = ( "+" | "-" | "!" ) unary | primary ;
primary      = number | time_literal | boolean | string_literal | identifier
             | field | call | "(" expression ")" ;
field        = "." identifier { "." identifier } ;
call         = identifier "(" [ expression { "," expression } [ "," ] ] ")" ;
time_literal = number ( "s" | "ms" | "us" ) ;
number       = integer [ "." digit { digit } ] ;
integer      = digit { digit } ;
identifier   = ( letter | "_" ) { letter | digit | "_" } ;
name         = identifier ;
string_literal = ? single- or double-quoted text with backslash escapes ? ;
letter       = "A".."Z" | "a".."z" ;
digit        = "0".."9" ;
```
