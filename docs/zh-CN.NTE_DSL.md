# NTE DSL 参考手册

`.nte` 脚本定义队伍、装备、目标和战斗动作。每次试验都从相同的配置开始，随后根据该次试验的实时战斗状态执行操作循环。

<a id="quick-start"></a>
## 快速上手

在 Studio 中运行下面的脚本，试试五秒的操作循环。真红开局能量全满，未穿戴装备。变轨技能一就绪就施放，冷却期间穿插普攻。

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

设置 `duration=5` 后，战斗时间一到五秒，模拟就会结束，即使动作仍在进行。如果只想打出五次攻击，请改用 `options stop=victory iteration=1;`，并将循环替换为 `shinku attack:5;`。

| 想要完成的操作 | 参考章节 |
| --- | --- |
| 设置模拟时长、试验次数或初始体力 | [选项](#options) |
| 配置装备或初始资源 | [角色与装备](#characters-and-equipment) · [附加属性](#additional-stats) |
| 添加木桩、受到的攻击或打断事件 | [目标](#targets) · [场景事件](#scenario-events) |
| 切换角色、瞄准、长按或闪避 | [操作循环](#rotation) · [动作参数](#action-parameters) |
| 安排下次输入时机或等待能量 | [计时与等待](#time-and-waiting) |
| 查看或修改战斗状态 | [实时字段](#live-fields) · [赋值语句](#set-statements) |
| 编写条件和循环 | [表达式与流程控制](#expressions-and-control-flow) |
| 试用队伍循环或查看语法 | [示例](#examples) · [语法](#grammar) |

<a id="script-structure"></a>
## 脚本结构

1. 以一条 `options` 语句开头。选项中可以使用算术表达式和字面量。
2. 声明一至四名不同的角色、至少一个目标，并用 `active` 指定唯一的首发角色。请先声明角色，再为其添加装备或选中该角色。场景事件要写在所引用的角色和目标之后。
3. 编写操作循环。第一个动作、等待、`let`、控制语句或实时写入操作会结束配置阶段。循环中不能再添加声明。

配置时可用 `const` 定义数值，供后续声明和操作循环共用。下文主要使用简短的代码片段。可直接运行的脚本见[快速上手](#quick-start)和[示例](#examples)。

```nte
const extra_atk = 0.1;
mint char lvl=80/80 awakening=[1,3] talent=8;
mint add stats atk%=0.2+extra_atk;  # Adds 30% of base ATK
```

要随脚本一起分享标题，请在第一条语句之前单独写一行 `#@name="Akane Rin · Stain / Blackbird / Elyms / Linko"`。Studio 会读取这条可选注释，并在重命名脚本时更新它。点击标题或铅笔图标即可重命名。没有名称注释时，自定义标题只保存在当前浏览器中，新粘贴的脚本会根据队伍自动命名。

<a id="names-and-values"></a>
### 名称与数值

- 声明、动作、赋值和调用以 `;` 结尾。代码块使用 `{` 和 `}`。空白和换行分隔词法单元。`#` 和 `//` 都可以作为单行注释的开头。
- 名称区分大小写。脚本 ID 直接写出，无需引号，例如 `akane`、`fork_door` 和 `streetboxer`。可在 Studio 的代码片段选择器中查看每个角色、武器和套装的准确拼写。选择文本值时需要引号，例如 `sync="akane"`。
- 声明中的字段用空格分隔，方括号内用逗号分隔。同一条声明中的每个键只能出现一次。未知名称或重复的键会报错。
- 把 `%` 写在**键名**上，值用比例表示。`resist%=0.2` 将抗性设为 20%，`atk%=0.2` 增加基础攻击力的 20%，`atk=200` 则直接增加 200 点攻击力。
- 时间默认以秒为单位。`0.2`、`0.2s`、`200ms` 和 `200000us` 表示相同时长。换算后的微秒数必须为整数。
- 算术运算采用精确值，`0.1+0.2 == 0.3` 为真。整数字段拒绝非整数，即使浮点运算会将其舍入为整数。数字字面量最多允许 1,000 位数字，最简分数的分子和分母各不超过 4,096 个二进制位。安全整数的绝对值不超过 9,007,199,254,740,991。

<a id="options"></a>
## 选项

```nte
options duration=120 iteration=1000 seed=42 input_delay=20ms swap_delay=60ms;
```

| 字段 | 默认值 | 含义 |
| --- | --- | --- |
| `strict` | `true` | 设为 `false` 后，遇到支持处理的阻碍时，模拟器会[等待或跳过动作并记录警告](#when-an-input-fails)，同时允许[暴击率超过 100%](#crit-rate-above-100)。 |
| `stop` | `time` | 在 `time` 模式下，若[操作循环提前结束](#ending-a-run)时仍有目标存活，模拟会失败。设为 `victory` 则在击败所有目标或操作循环结束时停止。 |
| `duration` | `time` 模式必填 | 相对战斗时长，必须为正。击败所有目标可使模拟提前结束。 |
| `iteration` | `1000` | Studio 中的试验次数，必须为正整数。命令行的 `run-script` 命令使用脚本指定的种子运行一次试验。 |
| `seed` | `42` | 非负安全整数。首次试验使用此种子，之后每次加一。 |
| `puka` | 省略 | 噗卡特训等级，取 0–20 的整数，对全队生效。在设置中留空即可省略。显式填写 `0` 时无加成。 |
| `crit` | `random` | `random` 对可暴击的动作命中进行随机判定。`fixed` 使这些命中均不暴击。浊燃每跳仍有 50% 的暴击概率。 |
| `workers` | 自动 | 新模拟中，Studio 在设为 `0` 时自动选择线程数，也可指定 `1` 至 `128` 个工作线程，含汇总线程。恢复模拟时只用一个线程。 |
| `input_delay` | `0` | 首次按键后，每次常规输入前的延迟，不能为负。 |
| `swap_delay` | `0` | 首次按键后，每次显式或隐式切换前的延迟，不能为负。 |

两种计时方式、末尾效果与延迟叠加规则见[计时与等待](#time-and-waiting)。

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

每次消耗体力后，恢复暂停两秒世界时间。切换角色不影响恢复，回满为止。消耗体力的闪避有 0.9 秒的角色独立冷却。角色效果可改变恢复情况。输入被拒绝时不消耗体力，恢复计时也不变。未配置体力时，只能执行无需计算体力的动作。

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
| 达芙蒂尔 | `start_resonance` | 同振，0–2 点，取整数，默认为 0。不会获得瞳中深渊，也不会获得幻影移行。 |
| 埃德嘉 | `start_keys` | 真理之匙，0–3 把，取整数，默认为 0。 |
| 哈尼娅 | `start_plot` | 主角光环，0–4 点，觉醒 1 后上限为 6。取整数，默认为 0。 |
| 哈索尔 | `start_power` | 闪送之力，0–6 点，取整数，默认为 0。 |
| 伊洛伊 | `start_moon` | 臆想，0–100，默认为 0。觉醒 1 会在入战时补满至 100。 |
| 九原 | `start_bullets` | 玫约子弹，0–6 发，取整数，默认为 0。 |
| 安魂曲 | `technique` | 常规变轨技能可选 `morning`（默认）、`tomato`、`tome`、`swallow`、`arachne` 或 `rider`。 |
| 残虹 | `start_kindling` | 蓄焰，取 0 或 1，默认为 0。 |
| 「零」 | `gender` | 整场战斗使用 `male`（默认）或 `female`。可写成 `zero char lvl=80/80 gender=female awakening=6 talent=9,10,10,8;`，也可在 `+params` 中填写 `gender=female`。两者共用 `zero` 指令和同一个队伍位置。性别会影响普攻和援护技的伤害结算方式，以及按键时机。 |

<a id="weapons-and-cartridges"></a>
### 武器与卡带

- `add weapon=...` 用于装备一把适配的武器。混频阶数须填写 `refine=1` 到 `refine=5`。可选字段 `lvl=current/cap` 默认为 `80/80`。
- 装备思考喵（`fork_mamen`）时，在武器声明中添加 `fons`。触发被动时该值必须是非负安全整数。零层请写 `fons=0`。
- `add cartridge=... count=...` 用于装备同一套装的 1–4 件卡带。只有已声明的两件套和四件套效果会自动生效。空幕和驱动块的属性请通过 `add stats` 添加。脚本不模拟布局和专精。

<a id="additional-stats"></a>
## 附加属性

多行 `add stats` 的数值会相加。所有值都必须非负。省略的键视为加 0，不影响角色固有属性和装备属性。

| 键 | 作用 |
| --- | --- |
| `hp`、`atk`、`def` | 固定数值。 |
| `hp%`、`atk%`、`def%` | 基础属性的加成比例。总值 = 基础值 ×（1 + 比例之和）+ 固定加成。 |
| `cr%`、`cd%` | 暴击率和暴击伤害加成。`cr%=0.3` 使暴击率增加 30 个百分点。 |
| `dmg%` | 通用伤害加成，适用于符合条件的物理伤害和心灵伤害。真实伤害不受影响。 |
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%` | 对应属性的攻击命中时，与 `dmg%` 相加，包括延迟命中和后台命中。 |
| `mental%` | 心灵伤害加成，独立于魂属性。 |
| `ci`、`bi` | 环合强度和倾陷强度的固定加成。不支持百分比。 |
| `ce%` | 充能效率，加到符合条件的回能倍率上。 |
| `heal%` | 治疗加成。每次治疗时读取治疗者的当前数值。 |
| `shield%` | 护盾生成加成。生成护盾时读取，已有护盾的容量保持不变。 |

<a id="crit-rate-above-100"></a>
### 暴击率超过 100%

使用 `crit=random` 时，严格模式要求战斗前的暴击率合计不超过 100%。如需超过此值，请设置 `strict=false`。两种模式下，战斗中的加成都可能使暴击率超过 100%。暴击率达到或超过 100% 时，命中必定暴击，照常计算暴击伤害，且不消耗随机数。

在宽松模式下启用随机暴击时，展开进度条下方的通知栏，即可查看哪些角色的暴击率超过了 100%。仅有提示信息时，通知栏为绿色。有操作循环警告时则为黄色。Studio 按角色汇总已完成的试验，显示以下数据。

- 暴击率超过 100% 的命中次数，以及这些命中在所有使用角色暴击率判定的命中中所占的比例。每个目标单独计数，暴击率固定或无法暴击的命中不计入统计。
- 这些命中造成的伤害占角色总伤害的比例。
- 仅统计这些命中的暴击率超出值，显示最小值、平均值和最大值。例如，暴击率为 112% 时，超出值为 12 个百分点。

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
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%` | `resist%` | 覆盖对应属性的通用抗性。 |
| `mental%` | `resist%` | 对直接心灵伤害和常规黯星的抗性，独立于 `psyche%`。 |
| `lvl` | `80` | 目标等级，取整数。按防御减免前的伤害计算受击时，等级必须为正。 |
| `original_atk` | 省略 | 初始攻击力，必须为非负整数。哈尼娅的黯星抽取效果用到该值时必填。 |
| `boss` | `false` | 对检查首领身份的效果，假定该目标为首领。 |
| `control_immune` | `boss` | 免疫控制，同时阻止依赖控制成功的效果。若要让首领可以被控制，请填 `boss=true control_immune=false`。 |

两个开关均填写 `true` 或 `false`。所有符合条件的目标都在范围内。实际命中对象由所选的[瞄准目标](#aim-and-switching)和各技能的目标数量上限决定。为目标设置攻击力不会自动安排其发动攻击。

<a id="break"></a>
### 倾陷

无倾陷条的木桩可省略倾陷字段。若要以满倾陷值开场，填写 `break_gauge` 和 `broken_duration` 即可，例如 `break_gauge=30 broken_duration=3s`。`max_break_gauge` 默认为 `break_gauge`。若开场时倾陷条未满或为空，请显式指定上限。倾陷值可用精确分数表示。上限和持续时间必须为正，当前倾陷值须在 0 到上限之间，含两端。

若浊燃和黯星在可倾陷目标上同时生效并触发失谐，请填写 `discord_fraction%`，取值范围为 `(0, 1]`。此项没有通用默认值。每次触发时，按原始倾陷值上限的指定比例扣减，再根据目标受到的倾陷效率调整扣减量。若上限为 30、当前剩余 15，效率正常时，`discord_fraction%=0.1` 会扣除 3，剩余 12。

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

每组动作只需写一次角色名。同一角色的输入用逗号分隔，按从左到右的顺序执行。后缀 `:N` 仅重复紧邻的前一个输入。如需动态计算次数，请使用[循环](#loops)。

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

<a id="aim-and-switching"></a>
### 瞄准与切换

- `active mint;` 指定首发角色，不触发切换。要求后台角色执行动作时，会先切换到该角色。
- 角色退场后，必须经过 900 毫秒的[绝对时间](#combat-clocks)才能再次入场。演出和时停都计入这段冷却。安魂曲还须等复制的变身结束。只要当前动作允许切换，其他已就绪的角色就能入场。
- 无论显式还是隐式切换，模拟器都会在 `swap_delay` 结束后的按键时刻检查即将入场的角色。严格模式下，过早返场会中止模拟。可在切换前写 `delay(...)` 调整时机。
- 严格模式下，对当前驻场角色显式执行 `swap` 会在按键时立即报错并停止模拟。若只想在需要时切换，请使用 `if !.mint.onfield { mint swap; }`。若只想让时间流逝，可用 `wait(200ms);` 并按需调整时长。
- 满足条件的切换会自动触发援护技。可以用 `.mint.support.ready` 检查是否就绪。显式执行 `swap` 后，可以先判断切换后的状态，再选择下一次输入。
- 在游戏中，动作动画期间切换角色可能自动触发普攻。模拟器会跳过这次普攻。若想在操作间隙补一次攻击，请写 `daffodil swap; daffodil attack;`。
- `target=t1` 使用不带引号的木桩 ID。显式指定的目标保持锁定，即使在未执行的分支中，指定的 ID 也必须存在。范围攻击仍可命中其他符合条件的目标。
- 未指定 `target` 时，每次按键都会在输入延迟结束后，按声明顺序瞄准第一个存活的木桩。切换和重复攻击每次都会重新选择。已锁定目标的攻击不会改换目标。当所有木桩被击败时，战斗结束。
- `mint swap[target=t1];` 指定切换的目标，也适用于符合条件的援护技和环合效果。`mint attack[target=t1];` 指定隐式切换之后的攻击目标。本次选择不改变后续输入的默认目标。

<a id="action-parameters"></a>
### 动作参数

参数写在动作名之后、重复次数之前，方括号内用逗号分隔。开关参数可填写 `true`、`false` 或计算结果恰好为 0 或 1 的表达式。可选开关默认关闭。每个动作只能使用该角色和招式支持的选项。

| 参数 | 用途 |
| --- | --- |
| `target=t1` | 选择[瞄准目标](#aim-and-switching)。 |
| `after=300ms` | 在玩家[上一次按键](#input-windows)恰好 300 毫秒后按下此键。 |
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

普通点按请省略 `hold`。长按时长由玩家指定，以秒为单位。下一次输入的时机还取决于招式和当前状态。

| 角色 | 示例与规则 |
| --- | --- |
| 小吱 | `attack` 是普攻，`attack[hold=0]` 是点按荒谷，`attack[hold=200ms]` 可从普攻衔接长按荒谷。`skill[hold=10s,stocks=3]` 为满仓预留第三次技能次数。 |
| 达芙蒂尔 | 即使使用 `attack[hold=0]` 也会选择长按普攻。前闪可暂时中断普攻，后闪则会取消普攻。 |
| 卡厄斯 | 使用 `attack[hold=1s]` 可直接发动裁断。更短且大于零的长按需要有效的连击或衔接窗口。 |
| 哈尼娅 | `attack[hold=200ms]` 会使用超异科魔法炮。更短的长按按点按处理。 |
| Exe | 在普攻的长按窗口中执行 `attack[hold=50ms]` 可触发纵深侵入。 |
| 哈索尔 | `attack[hold=1.5s,launchable=false,landing=3s,height_bonus%=0.5]` 选择下落路线。须显式配置体力。 |
| 妮夏 | 「逸散思绪」达到 100 点时，`skill:4` 会进入「超共感」状态并打出「显现惧形」的全部三段攻击。若仍有「凝实情感」，可用 `attack[hold=200ms]` 发动「将军」。 |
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

按顺序写出按键即可。模拟器会根据下一次按键选择最早可用的衔接时机，同时考虑闪避方向和长按时长。例如，`lacrimosa skill, attack;` 会在 `rider` 形态下将后续砸击加入队列，`blackbird attack, attack[hold=200ms];` 则会衔接长按攻击。

自动选择攻击、变轨技能和极轨终结的输入时机时，模拟器会保留当前动画尚未结算的直接命中和效果，结算后可以跳过后摇。独立飞行的弹道、场地效果和持续伤害各自计时。跳跃和闪避可能打断后续命中。若角色没有切换限制，常规点按的变轨技能可在[切换](#aim-and-switching)后继续在后台生效。

模拟器会在可能衔接的各个时刻检查决定下一次即时输入的条件。期间发生的事件可能改变选择。显式等待、写入状态（包括声明变量或赋值）或单纯读取状态时，当前动作按常规时序结束。衔接时机未知时也一样。

<a id="exact-presses"></a>
#### 精确按键

在下一个按键上添加 `after`，按战斗绝对时间指定距玩家上一次按键的间隔。若当即选定了精确输入，其参数会在上一次按键时求值。例如，残虹的长按普攻分为两个阶段。进入第二阶段时不会重新计时，也不会重新对已选按键求值。

| 操作循环 | 结果 |
| --- | --- |
| `nanally skill, burst;` | 等变轨技能的命中和效果结算后再使用极轨终结。 |
| `nanally skill, burst[after=0ms];` | 在同一时刻先处理已到期的事件，再尝试使用极轨终结。 |
| `nanally skill, burst[after=300ms];` | 在按下变轨技能恰好 300 毫秒后尝试使用极轨终结。 |
| `nanally skill; delay(300ms); nanally burst;` | 在自动衔接时机的基础上再延迟 300 毫秒。 |
| `nanally skill; wait(0); nanally burst;` | 等待变轨技能的常规后摇结束。 |

已就绪的极轨终结可以打断同一角色的攻击或变轨技能，包括曳尔沐的第二段和第三段变轨技能。被打断的动画所关联的后续命中和效果会丢失。已结算的消耗和伤害保持不变。其他按键仍须满足各自的输入条件。若按键过早而无法执行，模拟会在指定时刻报错。

间隔必须非负，精度可达微秒。精确按键会取代该次输入的 `input_delay` 或 `swap_delay`。若角色在后台，间隔应用于隐式切换，后续技能按常规时序执行。精确按键必须有前一次按键作为起点，指定时刻不能早于当前时间，也不能对同一按键同时使用 `delay()`。

<a id="when-an-input-fails"></a>
### 输入失败时

切换、延迟和同一时刻的事件处理完毕后，模拟器才会检查实际输入。默认情况下，能量不足、仍在冷却或无法衔接都会使模拟在该输入处停止。诊断信息会列出尝试的输入及其绝对战斗时间。若相对时间不同，则同时显示两者。冷却和后摇错误会显示剩余秒数，能量和体力错误会显示当前值、消耗量和缺口。严格模式不会自动重试。可用[就绪检查](#live-fields)选择其他动作，或在明确需要等待的事件时显式等待。不支持的组合以及伤害效果所需输入缺失也会产生诊断信息。失败或未完成的模拟无法参与有效对比。

在 Studio 中将 **动作受阻时** 设为 **宽松**，或在脚本中写入 `options duration=120 strict=false;`。设置会随脚本一起保存。运行中普通按键受阻时，模拟器会记录警告并按以下规则处理。

- 等待变轨技能、极轨终结、闪避和切换的冷却结束，等待已知的后摇和切换限制解除、技能次数定时补充或可预测的体力恢复。等待后根据实时状态重新检查输入。期间时间正常推进，命中和效果照常结算。配置的输入延迟只应用一次。
- 若被动回复或待结算的战斗事件能补足能量，则等待，否则跳过该动作。极轨终结能量条也用于计算浔施放变轨技能和极轨终结所需的非闭合时计，以及真红首次施放极轨终结所需的桀骜斗志。
- 跳过重复切换、未取得使用资格的动作、已达姿态次数上限的动作，以及资源不足且无法确定何时恢复的动作。例如，黑羽的变轨技能可用时间已过，或真红的清醒边缘不足。被拒绝的按键不会产生消耗。已完成的切换仍然有效。

精确按键 `after`、不支持的动作、无效参数、执行上限和[操作循环提前结束](#ending-a-run)仍按正常规则报错。请确保即使所有动作都被跳过，循环也能推进时间。

展开进度条下方的黄色提示条，可查看受影响的试验、等待时间和跳过的输入。每个角色的每种受阻原因最多显示五行源码。顶部的平均值涵盖所有已完成的试验。每个角色的平均等待时间只统计受影响的试验。回放的事件日志会显示每次尝试。

<a id="time-and-waiting"></a>
## 计时与等待

<a id="combat-clocks"></a>
### 战斗计时

**相对时间**衡量战斗进度，在常规极轨终结动画和浔的时停期间暂停。**绝对时间**衡量模拟经过的总时间，包含上述暂停时段。

| 输入或数值 | 计时基准 | 暂停期间的行为 |
| --- | --- | --- |
| `.time`、`duration`（`stop=time` 模式） | 相对时间 | 已用时间和时限进度同时冻结。 |
| `wait`、`wait_until`、输入延迟、角色返场冷却 | 绝对时间 | 时间继续流逝。 |
| `incoming`、`hurt every`、`dummy` | 世界时间 | 保留剩余延迟，直到世界恢复运行。 |
| `interrupt`、`combat` | 绝对时间 | 事件仍按预定时间发生。 |
| `.duration`（`stop=victory` 模式） | 绝对时间 | 即使填写了 `duration`，返回的仍是独立的安全时限。 |

例如，经过一段两秒的演出后，`wait_until(10s);` 可能在 `.time` 为八秒时就结束。根据战斗进度做判断时请使用 `.time`。Studio 默认按相对时间计算 DPS。要把暂停时段计入 DPS，请在结果中选择“绝对时间”。

在“回放”中选择“相对时间”，播放和拖动进度条时就会跳过暂停时段。所有命中仍会计入统计。要查看暂停期间发生的事，请切换到“绝对时间”。两种模式下都可以逐个查看事件。

<a id="delays-and-waits"></a>
### 延迟与等待

| 语句 | 使用场景 |
| --- | --- |
| `delay(20ms);` | 在自动衔接时刻的 20 毫秒后按下下一个键。此时前一个动作可能仍在进行。 |
| `wait(0.5);` | 让当前动作正常结束，再等待半秒。 |
| `wait_until(10s);` | 等到绝对时间达到 10 秒。若已超过该时刻，立即继续。 |
| `wait_for_energy(60);` | 等待驻场角色的能量达到至少 60 点。阈值须为 0 到能量上限之间的整数。 |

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

等待能量时，模拟器会跟踪实际回能，包括被动恢复。等待只检查能量阈值，冷却或其他要求仍可能阻止下一步动作。时限内无法达到阈值时，本次模拟视为未完成。

<a id="ending-a-run"></a>
### 模拟结束条件

- 使用默认的 `stop=time` 时，除非所有目标均已被击败，否则操作循环必须覆盖完整的相对时长 `duration`。若提前用尽输入，模拟会立即失败并报告剩余时间。若要让延迟效果在时限内继续结算，可在末尾加上 `while .time < .duration { wait(.duration - .time); }`。这个循环会考虑按绝对时间等待期间发生的暂停。到达时限时，无论正在执行动作还是常规等待，模拟都会停止。后续输入和命中不计入结果。
- 使用 `stop=victory` 时，击败所有目标或完成操作循环均视为成功结束。效果可在最后一次输入的完成窗口或末尾等待期间结算。添加 `wait(2s);` 可再计入两秒内的延迟命中。脚本中填写的 `duration` 不决定此模式的结束时刻。
- 独立的绝对时间安全上限默认为 3,600 秒。暂停也会消耗这段时间。因安全上限而提前停止的模拟视为未完成。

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
| `.name.energy`、`.name.energymax` | 当前能量与上限。真红对应的是桀骜斗志。 |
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
| 曳尔沐 | `connection`, `optical_illusion`, `consumed_stacks`, `on_the_line` | `power_e1`, `power_e2` | — |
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

`let` 声明可变数值，`const` 在声明时固定数值。每个代码块都有独立的作用域。赋值会更新最近一层作用域中的同名变量。在同一作用域内重复声明名称或给常量赋值都会报错。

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

wait_for_energy(120);
hotori burst;
while .hotori.time_stop.active {
    hotori attack;
}
mint swap, skill, attack:3;
```

<a id="studio-team-rotations"></a>
### Studio 队伍循环

可在 Studio 的队伍列表中找到以下完整脚本。

- [明音凛 · 浸染](../presets/studio/akane-stain.nte)选择灵可的搭档，并在每次极轨终结后打出三套普攻。
- [浔 · 创生](../presets/studio/hotori-blossom.nte)在重复的队伍循环中利用太刀输入窗口。
- [小吱 · 盈蓄](../presets/studio/chiz-charge.nte)在切换前检查剩余技能次数和环合值。
- [Exe · 黯星](../presets/studio/exe-nova.nte)在普攻后衔接短暂长按，并检查方程构建状态。
- [残虹 · 倾陷](../presets/studio/zankou-break.nte)等待强化离魂错，并检查能否无消耗施放极轨终结。

<a id="grammar"></a>
## 语法

以下 EBNF 描述语句结构。上文表格列出了有效的字段名、必填值和允许的组合。引号内的内容按原样书写，方括号表示可选部分，花括号表示重复。

```ebnf
script       = options { declaration | constant | technique } { statement } ;
options      = "options" pair { pair } ";" ;
declaration  = character | weapon | cartridge | stats | target | active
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
