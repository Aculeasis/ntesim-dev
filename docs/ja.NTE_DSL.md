# NTE DSL リファレンス

`.nte`スクリプトには、チーム編成、装備、ターゲット、戦闘中の行動を記述します。各試行は同じ設定から始まり、その試行の戦闘状況に応じてローテーションを実行します。

<a id="quick-start"></a>
## クイックスタート

次のスクリプトをStudioに貼り付けて実行します。真紅はスキルが使えるたびに発動し、合間に通常攻撃を挟みます。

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

`duration=5`では行動の途中でも戦闘時間が5秒に達すると終了します。決まった手順だけを試すには、先頭行を`options stop=victory iteration=1;`に、ループを`shinku attack:5;`に置き換えます。ターゲットが生き残っていても手順が終われば終了します。

| 目的 | 参照先 |
| --- | --- |
| 実行時間、試行回数、初期スタミナを設定する | [オプション](#options) |
| ビルドや初期リソースを設定する | [キャラと装備](#characters-and-equipment) · [追加ステータス](#additional-stats) |
| ステータス配分を比較する | [クリティカルの配分](#crit-balance) · [ダメージ計算式](#damage-formula) |
| ダミー、被弾、行動中断を追加する | [ターゲット](#targets) · [シナリオイベント](#scenario-events) |
| 交代、照準、長押し、回避を行う | [ローテーション](#rotation) · [行動パラメーター](#action-parameters) |
| 次の入力のタイミングを調整する、エネルギーを待つ | [時間と待機](#time-and-waiting) |
| 戦闘状態を参照・変更する | [戦闘中のフィールド](#live-fields) · [set文](#set-statements) |
| 条件分岐やループを書く | [式と制御フロー](#expressions-and-control-flow) |
| チームのローテーションを試す、構文を確認する | [サンプル](#examples) · [文法](#grammar) |

<a id="script-structure"></a>
## スクリプトの構成

1. 先頭に`options`を1回だけ書きます。ここではリテラルと算術式が使えます。定数や戦闘中のフィールドはまだ使えません。
2. 異なるキャラを1～4人、ターゲットを1体以上宣言し、`active`で最初に出場するキャラを1人指定します。装備の追加やキャラの選択は、そのキャラの宣言後に行います。シナリオイベントは、参照するキャラとターゲットの宣言後に記述します。
3. ローテーションを書きます。行動、待機、`let`、制御文、戦闘中のフィールドへの書き込みのいずれかが最初に現れた時点で設定は終了します。

設定中に`const`で定義した数値は、その後の宣言やローテーションで使えます。スクリプト全体は[クイックスタート](#quick-start)と[サンプル](#examples)を参照してください。

```nte
const extra_atk = 0.1;
mint char lvl=80/80 awakening=[1,3] talent=8;
mint add stats atk%=0.2+extra_atk;  # Adds 30% of base ATK
```

スクリプトに名前を付けるには、最初の文の前に`#@name="Mint"`を単独の行に書きます。

<a id="names-and-values"></a>
### 名前と値

- 宣言、行動リスト、代入、単独の呼び出しの末尾には`;`を付けます。ブロックは`{`と`}`で囲みます。`#`と`//`から行末まではコメントです。
- 名前の大文字と小文字は区別されます。`akane`、`fork_door`、`streetboxer`などのスクリプトIDは引用符なしで書きます。Studioのコード選択画面で各キャラ、武器、セットの正確な表記を確認できます。文字列で選択する場合は`sync="akane"`のように引用符で囲みます。
- 宣言のフィールドは空白、角括弧内の項目はカンマで区切ります。各キーは1つの宣言につき1回だけ書けます。未知の名前や重複したキーはエラーになります。
- `%`は**キー**に付け、値は割合で書きます。`resist%=0.2`は耐性を20%に設定し、`atk%=0.2`は基礎攻撃力の20%を加算し、`atk=200`は攻撃力を固定値で200加算します。
- 時間の既定単位は秒です。`0.2`、`0.2s`、`200ms`、`200000us`はいずれも同じ長さです。マイクロ秒に換算した値が整数になるように指定します。
- 小数は`0.5`のように小数点の前にも数字を書きます。計算は厳密なので`0.1+0.2 == 0.3`は真です。整数の項目に端数のある値は指定できません。安全な整数の絶対値の上限は9,007,199,254,740,991です。

<a id="options"></a>
## オプション

```nte
options duration=120 iteration=1000 seed=42 input_delay=20ms swap_delay=60ms;
```

| フィールド | 既定値 | 意味 |
| --- | --- | --- |
| `strict` | `true` | `false`にすると、[実行できない入力で待機するか、その入力をスキップします](#when-an-input-fails)。 |
| `stop` | `time` | `time`では、ターゲットが生き残ったまま[ローテーションが制限時間より早く終わる](#ending-a-run)と失敗します。`victory`を指定すると、ターゲットの全滅またはローテーション終了まで実行します。 |
| `duration` | `time`では必須 | 正の相対戦闘時間。全ターゲットを倒すと早く終了することがあります。 |
| `iteration` | `1000` | Studioでの試行回数を正の整数で指定します。CLIの`run-script`はスクリプトのシードで1回だけ実行します。 |
| `seed` | `42` | 0以上の安全な整数。このシードから始め、試行ごとに1ずつ増やします。 |
| `puka` | 省略 | チーム全員に適用するプカ特訓のレベル（0～20の整数）。`0`ではボーナスが付きません。 |
| `workers` | 自動 | Studioの新規実行では`0`で自動選択、`1`～`128`で集計用を含むワーカー数を指定します。再開時は1つだけ使います。 |
| `input_delay` | `0` | 初回入力後、通常の各入力の前に加える0以上の遅延。 |
| `swap_delay` | `0` | 初回入力後、明示的な交代と自動交代のそれぞれの前に加える0以上の遅延。 |

遅延の加算方法と終了条件は[時間と待機](#time-and-waiting)を参照してください。

<a id="shared-stamina"></a>
### 共有スタミナ

同じ`options`文に次の4項目をすべて指定すると、交代してもチーム共通のスタミナを引き継ぎます。スタミナを消費する回避やその派生技など、一部の行動にはこの設定が必要です。

```nte
options duration=10 iteration=1
    stamina_capacity=100 initial_stamina=80
    stamina_use_efficiency%=1 stamina_recovery_rate=10;
```

| フィールド | 値 |
| --- | --- |
| `stamina_capacity` | 上限。正の値を指定します。 |
| `initial_stamina` | 初期値。0以上、上限以下で指定します。 |
| `stamina_use_efficiency%` | 正の消費倍率。`1`ならダッシュでスタミナを15消費します。 |
| `stamina_recovery_rate` | ワールド時間が1秒進むごとの回復量。0で回復を無効にします。 |

消費のたびに[ワールド時間](#combat-clocks)で2秒間、回復が止まります。交代しても残量と回復タイマーは引き継がれます。スタミナを消費する回避のクールダウンはキャラごとに0.9秒です。受け付けられなかった入力ではスタミナを消費せず、回復タイマーも変わりません。

<a id="characters-and-equipment"></a>
## キャラと装備

```nte
mint char lvl=80/80 awakening=[1,3] talent=8
    +params=[start_energy=0,start_hp%=0.75];
mint add weapon=fork_lingganzhongjiezhe refine=1 lvl=80/80;
mint add cartridge=firefliesandtheforest count=4;
mint add stats hp=5600 atk=420 cr%=0.28 cd%=1.16;
```

<a id="character-declaration"></a>
### キャラの宣言

キャラごとに`lvl`、`awakening`、`talent`が必要です。装備と追加ステータスは任意です。

| フィールド | 意味 |
| --- | --- |
| `lvl=80/80` | 現在のレベルと上限。育成段階に合った組み合わせを指定します。 |
| `awakening=3` | 先頭から3つの効果を選択します。段階は0～6で指定します。 |
| `awakening=[1,3]` | 段階の代わりに1～6の効果を重複なく任意の順で列挙します。`[]`では何も選択しません。 |
| `talent=8,8,8,6` | 通常攻撃、バイレールスキル、EXレール終結、サポートスキルの順に、育成で上げたレベルを指定します。各レベルはキャラの育成段階で到達できる範囲に限ります。 |
| `talent=6` | 4つすべてをレベル6に設定します。`talent=6,6,6,6`と同じです。 |

`awakening=[1,3]`では覚醒レベル2で効果1と3が解放されます。共鳴ボーナスは選択数が3個と6個のときに発動します。レベルにはボーナス適用前の値を入力してください。

<a id="initial-parameters"></a>
### 初期パラメーター

任意項目は`char`行に直接書くか、`+params=[...]`にまとめます。初期値は戦闘開始時の効果よりも先に適用されます。事前に設定したリソースは戦闘中の獲得には数えません。

| フィールド | 既定値 | 指定可能な値 |
| --- | --- | --- |
| `start_hp` | 最大 | 実際の最大HP以下の正の整数。 |
| `start_hp%` | 最大 | 0より大きく1以下の割合。`start_hp`との併用はできません。 |
| `start_energy` | 最大 | 0以上、上限以下の整数。潯のみ端数も指定できます。真紅の上限は60、潯は120です。 |
| `start_cycle` | `0` | 異能連環の連環値。0～100の整数。 |

`start_hp%`には装備と追加ステータスを反映した最大HPを使います。端数は一度だけ切り捨て、HPが0になった場合はエラーになります。

| キャラ | 追加フィールド | 値と既定値 |
| --- | --- | --- |
| アドレー | `start_karma` | 業のスタック数。0～20の整数、既定値0。 |
| 明音凛 | `start_string_energy` | 弦音。0～30の整数、既定値0。覚醒効果3個の共鳴で戦闘開始時の下限が30になります。 |
| クロバネ | `start_malice` | 怨念。0～60、既定値0。生存中なら戦闘開始時に20獲得します。 |
| カオス | `start_crime` | ギルト。0～1000、既定値0。 |
| ちぃちゃん | `start_grains`、`start_loans` | 金穀の貯蓄とローンの借入元本。既定値はどちらも0。上限はレベルと覚醒1によって変わります。 |
| ちぃちゃん | `start_skill_stocks` | スキルのストック数。0～3の整数、既定値3。 |
| ダフォディール | `start_resonance` | 共振。0～2の整数、既定値0。眼の解放やファントムシフトの付与はありません。 |
| エドガー | `start_keys` | 真理の鍵の数。0～3の整数、既定値0。 |
| ハニア | `start_plot` | 主役オーラ。0～4の整数、覚醒1で上限6。既定値0。 |
| ハソール | `start_power` | サンダースピード。0～6の整数、既定値0。 |
| イロヒ | `start_moon` | 白昼夢。0～100、既定値0。覚醒1で戦闘開始時に100まで回復します。 |
| 九原 | `start_bullets` | 薔薇の弾丸の数。0～6の整数、既定値0。 |
| レクイエム | `technique` | 通常時のスキルを`morning`（既定値）、`tomato`、`tome`、`swallow`、`arachne`、`rider`から選択します。 |
| 残虹 | `start_kindling` | 蓄焔。0または1、既定値0。 |
| 「零」 | `gender` | `male`（既定値）または`female`。どちらもIDは`zero`です。選択は戦闘中の通常攻撃とサポートスキルのヒット内容や入力タイミングに影響します。 |

<a id="weapons-and-cartridges"></a>
### 武器と駆動コア

- `add weapon=...`で装備可能な武器を1つ装備します。ミキシング段階は`refine=1`から`refine=5`のいずれかを指定します。任意項目`lvl=current/cap`の既定値は`80/80`です。
- 思考ニャン（`fork_mamen`）を使う場合は武器の行に`fons`を追加します。パッシブ発動時に0以上の安全な整数が必要です。0スタックなら`fons=0`と書きます。
- `add cartridge=... count=...`で同じセットの駆動コアを1～4点装備します。自動適用されるのは宣言した2点・4点セットの効果だけです。ギアと駆動ブロックのステータスは`add stats`で指定します。配置と特化はシミュレーションの対象外です。

<a id="additional-stats"></a>
## 追加ステータス

ギアや駆動ブロックのボーナスと常時有効な戦闘補正は`add stats`で入力します。キャラ固有のステータス、武器のステータス、宣言したセット効果は自動で反映されます。値は0以上で、複数行に分けると合算されます。

不動産ボーナスなど、チーム全員に常時適用されるボーナスには`party add stats`を使います。

```nte
party add stats cr%=0.04;  # Real estate: +4 percentage points of CRIT Rate
party add stats atk%=0.10 hp=500;
```

チーム共通の行では、個人用と同じキーと厳密な計算式を使えます。設定内で先に定義した定数も参照できます。設定内ならキャラ宣言の前後どちらに書いても構いません。各行は最終編成の全員に、出場中か控えかを問わず1回ずつ適用されます。他の行、個人の追加分、プカ特訓のボーナスとは加算されます。初期HPの割合は、これらを反映した最大HPを基準にします。ビルドエディターではチーム共通分を別に扱うため、個人の合計には含めないでください。

| キー | 加算内容 |
| --- | --- |
| `hp`、`atk`、`def` | 固定値。 |
| `hp%`、`atk%`、`def%` | 基礎値に対する割合。合計 = 基礎値 × (1 + 割合の合計) + 固定値の合計。 |
| `cr%`、`cd%` | クリティカル率とクリティカルダメージのボーナス。`cr%=0.3`はクリティカル率を30ポイント加算します。 |
| `dmg%` | 汎用ダメージ強化。対象となる物理・精神ダメージにも適用されます。確定ダメージには適用されません。 |
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%`、`mental%` | ダメージタイプが一致するヒットで`dmg%`に加算するボーナス。遅延ヒットや控えからのヒットも含みます。 |
| `ci`、`bi` | 連環パワーとブレイクパワーの固定値。`bi`はブレイクダメージを上げますが、ゲージの減少量は変わりません。 |
| `ce%` | 対象となるエネルギー獲得の倍率に加算するチャージ効率。 |
| `heal%` | 治療アップ。回復のたびに回復役の値を参照します。 |
| `shield%` | シールド付与量ボーナス。付与時の値を参照し、既存のシールドの耐久値は変わりません。 |

<a id="combat-modifiers"></a>
### 戦闘補正

| キー | 加算内容 |
| --- | --- |
| `attack_dmg%` | 通常攻撃ダメージ強化。適用の判定には、入力したコマンドにかかわらず、実際に与えたダメージの分類を使います。 |
| `skill_dmg%` | スキルダメージ強化。重撃、落下攻撃、サポートスキルのダメージはそれぞれ独自の分類に従います。 |
| `burst_dmg%` | EXレール終結のダメージ強化。終結で発生した効果が与えるダメージも、必ずしも終結ダメージに分類されるとは限りません。 |
| `summon_dmg%` | 召喚物ダメージと明示されたヒットのダメージ強化。控えからの攻撃、遅延攻撃、追撃というだけでは対象になりません。 |
| `resist_pen%` | 精神ダメージと通常の物理ダメージを含む、全タイプ共通の耐性貫通率。 |
| `anima_pen%`、`chaos_pen%`、`cosmos_pen%`、`incantation_pen%`、`lakshana_pen%`、`psyche_pen%`、`mental_pen%` | 指定したタイプの耐性貫通率を上書きします。省略したタイプは`resist_pen%`の値を引き継ぎ、明示的に0を指定すると0になります。 |

適用されるボーナスは同じ[ダメージ強化枠](#damage-factors)に加算されます。召喚物ダメージ強化は通常攻撃、スキル、終結のいずれかの強化と併用できます。耐性貫通は反応とブレイクにも適用されます。

タイプ別の耐性貫通率は、チーム共通分と個人分でそれぞれ上書きを適用してから合算します。例えば`party add stats resist_pen%=0.10;`と`mint add stats resist_pen%=0.20 mental_pen%=0;`を指定すると、ミントの耐性貫通率は精神が10%、その他が30%です。個人分を0にしてもチーム共通分は残ります。

```nte
mint add stats burst_dmg%=0.30 resist_pen%=0.25 mental_pen%=0;
```

<a id="targets"></a>
## ターゲット

ターゲットは移動しないダミーです。宣言順に1体目が`t0`、2体目が`t1`となります。それぞれに`hp`、`resist%`と、`def`か`lvl`の少なくとも一方を指定します。両方を指定した場合、`def`で防御力、`lvl`でレベルが決まります。

```nte
target hp=10000000 lvl=80 resist%=0.2 psyche%=0.1 mental%=0.3;
target hp=5000000 def=800 resist%=0 boss=true
    break_gauge=15 max_break_gauge=30 broken_duration=3s discord_fraction%=0.1;
```

| フィールド | 既定値 | 意味 |
| --- | --- | --- |
| `hp` | 必須 | 初期HP。正の整数。 |
| `max_hp` | `hp` | 最大HP。`hp`以上の整数。 |
| `def` | `600 + 6 × lvl` | 現在の防御力。0以上の整数。例えば`lvl=80`なら既定の防御力は1080です。 |
| `base_def` | `def` | 基礎防御力に応じて変化する効果が参照する値。0以上の整数。 |
| `resist%` | 必須 | 共通の耐性を割合で指定します。 |
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%`、`mental%` | `resist%` | 指定したダメージタイプの耐性を共通値から変更します。 |
| `lvl` | `80` | ターゲットのレベルを整数で指定します。防御適用前のダメージから被ダメージを計算する場合は正の値が必要です。 |
| `original_atk` | 省略 | 初期攻撃力。0以上の整数。ハニアが暗星による抽出でこの値を使う場合は必須です。 |
| `boss` | `false` | ボス判定を行う効果でボスとして扱います。 |
| `control_immune` | `boss` | 行動制限を無効にし、制限の成功を条件とする効果も防ぎます。行動制限が効くボスには`boss=true control_immune=false`を指定します。 |

2つのフラグには`true`または`false`を指定します。対象になり得るダミーはすべて射程内にいます。実際に命中する相手は、選択した[照準対象](#aim-and-switching)と各スキルの対象数などの制限で決まります。ターゲットに攻撃力を設定しただけでは被弾は発生しません。

<a id="break"></a>
### ブレイク

ゲージのないダミーではブレイク関連の項目を省略します。満タンで開始するには、`break_gauge=30 broken_duration=3s`のように`break_gauge`と`broken_duration`を指定します。`max_break_gauge`の既定値は`break_gauge`です。ゲージが一部減った状態や空の状態で始める場合は最大値を明示してください。ゲージには端数も正確に指定できます。最大値と持続時間は正の値、現在値は0以上かつ最大値以下にします。

ゲージが空になるとチームがブレイクダメージを与えます。ブレイク状態自体には被ダメージを増やす効果はありません。`broken_duration`は元の上限まで回復するのに必要な[ワールド時間](#combat-clocks)です。ブレイク前に上限が半分になれば、回復時間も半分になります。

ブレイク可能なターゲットに濁燃と暗星で失諧が発動する場合、`discord_fraction%`に0より大きく1以下の値を指定します。発動ごとに元の上限に指定の割合を掛け、ターゲットが受けるブレイクの効率で補正した分だけゲージが減ります。最大30で残り15、効率が通常なら、`discord_fraction%=0.1`で3減って12になります。

<a id="scenario-events"></a>
## シナリオイベント

初期設定でイベントを予約します。ローテーションの待機中やキャラの行動中にも発生します。時刻は0以上とし、対象のキャラとターゲットは先に宣言します。時間の停止については[戦闘中の時計](#combat-clocks)を参照してください。

<a id="scenario-damage-fixed-incoming-and-periodic-hurt-every"></a>
### シナリオによる被ダメージ（時刻指定の`incoming`と周期指定の`hurt every`）

```nte
incoming mint at=250ms damage=500;
incoming mint at=1s damage=1000 source=t0 basis=before_defense;
hurt every interval=2s,3s amount=100,300 actor=active;
```

- `incoming`は交代後も指定したキャラに時刻`at`で命中します。`at`と`damage`は必須です。同時刻の時刻指定攻撃は宣言順に処理します。
- 既定の設定（`basis=externally_mitigated`）では`damage`は防御適用後の値です。`source=t0`で攻撃元のダミーを指定できます。`basis=before_defense`の場合は攻撃元が必須で、そのレベルと被弾キャラの現在の防御力からダメージを計算します。
- `hurt every`には`interval`と`amount`が必要です。それぞれ単一の値、または上下限をカンマで区切った範囲で指定します。両端の値も含みます。最初の間隔が経過すると1回目が命中し、以降は直前の命中時点から次の間隔を計ります。範囲内の値は試行のシードで一様に抽選します。固定値は乱数を消費しません。
- 間隔には正の値、ダメージ量には0以上の安全な整数を指定します。周期ダメージの既定値は`actor=active`で、命中時の出場キャラが対象です。`actor=mint`のように指定すると対象を固定できます。

シールドなど被弾時の効果によって実際のHP減少量は変わります。被ダメージを設定しても、回避やパリィの成功は指定されません。

<a id="dummy-events-and-interruptions"></a>
### ダミーイベントと行動中断

```nte
dummy t0 proximity at=100ms in_proximity=true;
dummy t0 attack_start at=500ms actor=hathor;
interrupt hathor at=1s;
combat hathor at=1500ms leaving=true;
```

| 宣言 | 効果 |
| --- | --- |
| `dummy … proximity` | 近接判定を使う効果に対して、`in_proximity=true`または`false`で近接条件を設定します。 |
| `dummy … attack_start` | 指定した`actor`を狙う攻撃の開始を通知します。ダメージは別途予約します。 |
| `interrupt name` | 指定時刻にそのキャラの行動を中断します。予約済みの効果が残るかどうかは行動によります。 |
| `combat name` | `leaving=true`で戦闘を離脱し、`leaving=false`で戦闘に入ります。出場キャラの切り替えとは独立しています。 |

いずれも`at`が必須です。ダミーの既定値は`t0`です。`dummy`の直後にIDを書くか、`target=t1`を1回指定します。これらのイベントで移動や敵AIが追加されることはありません。

<a id="rotation"></a>
## ローテーション

キャラ名を一度書き、入力をカンマで区切ります。`:N`は直前の入力だけを繰り返します。`:3`のように正の整数を直接書きます。回数が変数なら[`repeat n { mint attack; }`](#loops)を使います。

```nte
mint attack:3, skill;
sakiri swap;
sakiri attack[target=t1]:2;
```

最後の行では2回とも2体目のダミーを狙います。入力のたびにパラメーターを再評価し、その時点のコンボ段数、形態、リソースを使います。

<a id="actions"></a>
### 行動

| 入力 | 効果 |
| --- | --- |
| `attack` | 通常攻撃、または現在その代わりに使える攻撃を1回行います。 |
| `skill` | 現在のスキルを使います。再発動が可能になっていれば再発動します。 |
| `burst` | 現在のEXレール終結またはフィニッシュ技を使います。 |
| `swap` | 指定キャラに交代します。 |
| `special` | アドレー、イェルム、九原、ナナリは照準モードを切り替えます。レクイエムはダメージを与え、遠距離形態と近接形態を切り替えます。 |
| `arc` | 装備中の武器の調弧を発動します。沈黙の庭園、日蝕、通行正義、魔の書などに対応しています。 |
| `dash` | 回避します。極限回避やパリィを成功させるには明示的な指定が必要です。 |
| `jump` | 現在のキャラの状態が許せばジャンプや行動のキャンセルを行います。 |
| `plunge` | 指定した滞空時間と高さボーナスを使って着地時に攻撃します。 |

照準モードでは`attack`ごとに狙撃を1発行います。再度の`special`、成功した`dash`、`skill`、`burst`、または退場で照準を解除します。待機中は照準を維持します。レクイエムは遠距離形態で開始し、交代しても選択した形態を維持します。

ナナリは最後の発射前に照準を解除できます。入力遅延がゼロの場合、`nanally special, attack:3, special;`では2発しか命中しません。3発すべて当てるには、`nanally special, attack:3; wait(0); nanally special;`で最後の発射を待ってから解除します。

<a id="aim-and-switching"></a>
### 照準と交代

`active mint;`で交代を発生させずにミントから戦闘を開始します。控えキャラの行動を指定すると先にそのキャラに交代します。`swap`を明示すると、交代後の状態を調べてから次の行動を選べます。

- 再出場するには控えで[絶対時間](#combat-clocks)の900 msを過ごす必要があります。演出や時間停止も含みます。レクイエムはコピーした変身の終了も待つ必要があります。
- 明示した交代も自動交代も`swap_delay`の後で判定します。厳格モードでは早すぎる再出場や出場中のキャラへの`swap`で停止します。`delay(...)`でタイミングを調整し、`if !.mint.onfield { mint swap; }`で不要な交代を避けられます。
- モーション中の交代時にゲーム内で自動的に出ることがある通常攻撃は省略されます。出したい場合は`daffodil swap, attack;`と明示します。

**ターゲットの選択。** 既定では入力遅延の後、入力ごとに宣言順で最初の生存ダミーを選びます。繰り返しでも毎回選び直します。すでに対象が決まっている攻撃はその対象を維持します。

- `target=t1`でその入力の対象を2体目のダミーに固定します。対象が倒れると単体攻撃は外れることがあります。実行しない分岐でもIDは宣言済みのものに限ります。範囲攻撃はほかの対象にも当たります。
- `mint attack[target=t1];`は攻撃を`t1`に向けます。自動交代には既定の対象を使います。
- `mint swap[target=t1], attack[target=t1];`は交代（サポートスキルと[異能連環](#esper-cycle)を含む）と攻撃の両方を`t1`に向けます。

<a id="esper-cycle"></a>
### 異能連環

条件を満たす交代ではサポートスキルが自動発動し、通常は**退場するキャラ**の連環値を100消費します。開幕にミントのサポートを試すには、最初の出場キャラに`start_cycle=100`を設定し、ミントに交代する前に`.mint.support.ready`を確認します。サポートスキルが指定したダミーに命中し、そのダミーが生き残ると連環が発動します。属性の順序は問いません。

| 属性 | 連環 |
| --- | --- |
| 光 + 霊 | 創生 |
| 霊 + 呪 | 覆紋 |
| 呪 + 闇 | 濁燃 |
| 闇 + 魂 | 暗星 |
| 魂 + 相 | 浸染 |
| 相 + 光 | 延滞 |

<a id="action-parameters"></a>
### 行動パラメーター

行動名の後、繰り返し回数の前にパラメーターを書きます。角括弧内ではカンマで区切ります。フラグには`true`、`false`、または評価結果がちょうど0か1になる式を使えます。任意フラグの既定値は偽です。キャラと技が対応している項目だけを指定できます。

| パラメーター | 用途 |
| --- | --- |
| `target=t1` | ダミーのIDを引用符なしで指定し、[照準対象](#aim-and-switching)を選びます。 |
| `after=300ms` | 直前のプレイヤー入力からちょうど300 ms後に[入力時刻を指定](#exact-presses)します。 |
| `hold=200ms` | 0以上の時間だけ長押しします。発動する技、消費量、タイミングはキャラによります。 |
| `moving=true` | 長押しを明示したときに移動を指定します。白蔵の回避後の長押し攻撃などで使います。 |
| `approach=true` | ミントの通常攻撃1段目を接近行動に置き換え、次を2段目にします。 |
| `stocks=3` | ちぃちゃんのスキル長押しに所持ストックを2回分または3回分確保します。既定値は2です。 |
| `sync="akane"` | リンコのスキルの相手、または終結でのチームメンバーの順番を選びます。 |
| `airtime=500ms` | `plunge`から着地までの時間を正の値で指定します。 |
| `height_bonus%=0.5` | 0～1の割合。`plunge`では必須、ハソールの落下ルートでは任意です。 |
| `launchable=false`、`landing=3s` | ハソールの`attack`長押し、または明示的な`swap`長押しに両方を指定します。着地時間はその入力から計り、正の値を指定します。 |
| `back=true` | `dash`で後方回避を行います。既定の方向は前方です。 |
| `critical=true` | `dash`で極限回避が成功したものとします。 |
| `parry=true` | 対応する回避または登場時にパリィが成功したものとします。 |

<a id="holds-and-character-choices"></a>
### 長押しとキャラごとの選択

通常の入力では`hold`を省略します。`hold=0`を明示すると別の技になることがあります。次に入力できる時点は長押し時間と技の[入力受付時間](#input-windows)で決まります。

| キャラ | 記述例とルール |
| --- | --- |
| 白蔵 | 回避後の`attack[hold=200ms,moving=true]`で縦方向の派生を選びます。 |
| カオス | コンボ外から「ジャッジメント」を出すには`attack[hold=1s]`を使います。これより短く0より長い長押しには有効なコンボか派生の受付時間が必要です。 |
| ちぃちゃん | `attack`は通常攻撃、`attack[hold=0]`は「粗穀」の短押しです。`attack[hold=200ms]`では通常攻撃から長押しの「粗穀」に派生できます。`skill[hold=10s,stocks=3]`は「満倉」用に3回目のストックを確保します。 |
| ダフォディール | `attack[hold=0]`でも長押し通常攻撃になります。前方回避では通常攻撃を一時中断でき、後方回避ではキャンセルします。 |
| Exe | 通常攻撃の長押し受付中に`attack[hold=50ms]`を入力すると「深層ハック」を発動できます。 |
| ハニア | `attack[hold=200ms]`で「超異能課魔法砲」を選びます。これより短い入力は短押しです。 |
| ハソール | `attack[hold=1.5s,launchable=false,landing=3s,height_bonus%=0.5]`で落下ルートを選びます。スタミナの設定が必要です。 |
| イロヒ | `skill[hold=400ms]`で「トランス」を発動します。夢の世界の外で「まどろみの刻」に必要な「白昼夢」が足りない場合、`attack[hold=2s]`は通常攻撃の1段目になります。 |
| ミント | `attack[hold=3s]`には[共有スタミナ](#shared-stamina)の設定が必要です。次の一撃に必要なスタミナが足りなければ回転攻撃は途中で終了します。 |
| ナナリ | 照準モード以外では、`attack[hold=3s]`の1回で初撃から長押し中に到達した重撃の段階まで実行します。 |
| ニーシャ | 「ぐるぐる思考」が100のとき、`nitsa skill:4, attack[hold=300ms];`で「恐怖具現」の全3段から「チェックメイト」につなげます。 |
| 残虹 | `zankou attack[hold=200ms], skill;`で現実形態からの強化移行を指定します。どちらの終結にも`burst`を使います。 |

リンコのスキルでは味方1人または`"xiaozhen"`を指定できます。省略すると先頭の味方を選び、単独ならさだちゃんを選びます。終結では編成順が既定です。異なる味方を順番に最大3人まで指定するか、`sync=""`で選択をスキップします。

```nte
linko skill[sync="akane"];
linko burst[sync="akane,elyms,blackbird"];
```

<a id="dodges-and-counters"></a>
### 回避と反撃

スタミナを消費する回避や方向指定のある回避には[共有スタミナ](#shared-stamina)を設定します。`critical`と`parry`はそれぞれ独立に成功を指定します。どちらを指定しても消費、クールダウン、入力タイミングの制約は残ります。

- `nanally dash[critical=true], attack;`ではスタミナを消費して回避し、続けて極限反撃を行います。待機しても反撃の機会は残ります。別の行動や退場で失われます。ミントとExeも続けて`attack`を入力すると反撃できます。
- `dash[parry=true]`はクロバネ、ハソール、ハニア、ミント、Exeがスタミナを消費して回避する場合に使えます。成功時の動作はキャラによります。
- `daffodil swap[parry=true];`には別キャラからの交代と、ファントムシフトの残り使用回数が必要です。

`qte`、`riposte`、`parry`という独立したコマンドはありません。

<a id="jumps-and-plunges"></a>
### ジャンプと落下攻撃

```nte
mint jump, plunge[airtime=500ms,height_bonus%=0.5];
```

リンコ、ミント、残虹、「零」は`jump`が成功するたびに1回だけ`plunge`を使えます。ミントが次の地上行動を行うには着地か中断が必要です。任意の`hold`は落下攻撃の入力時に始まり、長押しに派生するには着地後まで押し続ける必要があります。

その他の対応キャラは`airtime`で空中からの開始を直接指定します。ハソールにはスタミナ設定が必要です。九原、レクイエム、早霧、真紅、翳には落下攻撃の入力がありません。

ジャンプと落下攻撃の対応状況は別々です。アドレー、海月、九原、レクイエム、早霧、真紅、翳は`jump`に対応していません。行動のキャンセル受付中に限りジャンプできるキャラもいます。

<a id="input-windows"></a>
### 入力受付時間

シミュレーターは回避方向と長押し時間を考慮し、次の入力を受け付ける最も早い時点で移行します。例えば`blackbird attack, attack[hold=200ms];`は長押しへの派生を選びます。`technique=rider`なら`lacrimosa skill, attack;`で叩きつけ追撃を予約します。

攻撃、スキル、終結のタイミングを自動で決める場合、現在のモーションに残っている直接ヒットと効果の発生を待ち、その後の硬直を省略できます。独立した飛び道具、フィールド、継続ダメージはそれぞれの時間軸で進みます。ジャンプや回避では後続のヒットが途切れることがあります。通常の短押しスキルは、交代制限がなければ[交代](#aim-and-switching)後も控えで続行できます。

`if`や`while`から直接入力に進む場合、受付開始時点で条件を判定できます。途中のヒットで選択が変わることもあります。待機、変数宣言、代入、フィールドへの書き込みや単独の読み取りでは行動の通常終了を待ちます。`wait(0);`なら余分な待機時間を加えずに硬直終了まで待てます。未定義の遷移でも通常終了を待ちます。

<a id="exact-presses"></a>
#### 入力時刻の指定

`after`は直前のプレイヤー入力からの[絶対時間](#combat-clocks)です。次の入力がすぐに決まる場合、そのパラメーターは直前の入力時点で評価します。長押しの段階が進んでも起点と値は変わりません。

| ローテーション | 結果 |
| --- | --- |
| `nanally skill, burst;` | スキルのヒットと効果が発生してから終結を使います。 |
| `nanally skill, burst[after=0ms];` | 同じ時刻に、発生時刻を迎えたイベントを処理してから終結を試みます。 |
| `nanally skill, burst[after=300ms];` | スキル入力のちょうど300 ms後に終結を試みます。 |
| `nanally skill; delay(300ms); nanally burst;` | 自動で決まる移行時刻に300 msを加えます。 |
| `nanally skill; wait(0); nanally burst;` | スキルの通常の硬直が終わるまで待ちます。 |

発動可能な終結は同じキャラの攻撃やスキルを中断できます。イェルムのスキル2段目と3段目も対象です。中断したモーションに伴う未発生のヒットや効果は取り消され、すでに消費したリソースや与えたダメージはそのまま残ります。指定時刻に入力できなければ`strict=false`でもエラーで終了します。

間隔は0以上で、マイクロ秒単位まで指定できます。時刻を指定した入力では、`input_delay`や`swap_delay`の代わりにこの間隔を使います。控えキャラの場合は自動交代に間隔を適用し、続く技は通常のタイミングで入力します。時刻指定には直前の入力が必要です。過去の時刻は指定できず、同じボタンに`delay()`を併用することもできません。

<a id="when-an-input-fails"></a>
### 入力が失敗する場合

交代、遅延、同時刻のイベントを処理してから各入力を判定します。既定の**厳格モード**では最初に入力が阻まれた時点で停止します。エラーには入力時刻（時計がずれていれば両方）と、残りクールダウン、硬直時間、リソースの不足量などが表示されます。[発動できるか確認](#live-fields)して別の行動を選ぶか、[待機](#delays-and-waits)してから再試行してください。

**緩和モード**を使うには`options`に`strict=false`を加えるか、Studioの**行動不可時の処理**で**緩和**を選びます。入力が阻まれると警告を記録し、待機またはスキップします。

| 入力できない理由 | 緩和モードでの処理 |
| --- | --- |
| クールダウン、硬直、一時的な交代制限、時間によるストック補充 | 制限の解除を待って再判定します。 |
| スタミナやエネルギーの不足 | 回復や予定済みのイベントで補える場合は待機し、それ以外はスキップします。 |
| 不要な交代、使用期限切れ、再使用の見通しがない技 | 入力をスキップします。すでに交代していれば元には戻りません。 |

再試行を待つ間も戦闘イベントは進み、入力遅延は一度だけ適用されます。スキップした入力ではリソースを消費しません。ループ内の全入力がスキップされても時間が進むようにしてください。

[入力時刻の指定](#exact-presses)、未対応の行動、不正なパラメーター、実行上限、[ローテーションの早期終了](#ending-a-run)には両モードで同じルールが適用されます。失敗や未完了の試行は有効な比較に使えません。

<a id="time-and-waiting"></a>
## 時間と待機

<a id="combat-clocks"></a>
### 戦闘中の時計

**相対時間**は通常の終結演出中と潯の時間停止中に止まります。通常のクールダウンやスタミナ回復などの**ワールド時間のタイマー**も一緒に止まります。**絶対時間**は常に進みます。ヒットでキャラのモーションが一時的に遅くなっても、`.time`とワールド時間は進みます。

| 入力・値 | 時計 | 停止中の扱い |
| --- | --- | --- |
| `.time`、`duration`（`stop=time`の場合） | 相対 | 経過時間も制限時間までのカウントも止まります。 |
| `wait`、`wait_until`、`after`、入力遅延、キャラの再出場クールダウン | 絶対 | 時間は引き続き経過します。 |
| `incoming`、`hurt every`、`dummy` | ワールド | ワールドが動き出すまで残り時間を維持します。 |
| `interrupt`、`combat` | 絶対 | 予定した時刻に発生します。 |
| `.duration`（`stop=victory`の場合） | 絶対 | `duration`の指定にかかわらず、独立した安全上限を返します。 |

例えば2秒間の演出が入ると、`wait_until(10s);`は`.time`が8秒の時点で終了することがあります。戦闘の進行に応じた判断には`.time`を使ってください。StudioのDPS計算は既定で相対時間を使います。停止時間も含めるには結果画面で「絶対」を選びます。

リプレイの「相対」では停止時間を飛ばしますが、すべてのヒットを集計します。停止中のヒットを見るには「絶対」を選びます。

<a id="delays-and-waits"></a>
### 遅延と待機

| 文 | 用途 |
| --- | --- |
| `delay(20ms);` | 自動で決まる移行時刻の20 ms後に次のボタンを押します。前の行動が続いている場合もあります。 |
| `wait(0.5);` | 行動が通常どおり完了してから0.5秒間待機します。 |
| `wait_until(10s);` | 絶対時間が10秒に達するまで待機します。すでに過ぎていればすぐに進みます。 |
| `wait_for_energy(60);` | 操作キャラのエネルギーが60以上になるまで待ちます。しきい値は0からそのキャラの上限までの整数です。 |

`wait_for_energy`は自然回復を含むすべてのエネルギー獲得を反映します。必要量に達してもクールダウンで次の行動が使えないことがあります。制限時間内に必要量に達しなければ試行は未完了になります。実行例は[エネルギーを待って交代する](#wait-for-energy-and-switch)を参照してください。

**入力遅延と待機の違い。** この例では`delay`が2回目の攻撃を20 ms遅らせます。`wait`はその攻撃が終わってからさらに500 ms待ちます。

```nte
mint attack;
delay(20ms);
mint attack;
wait(500ms);
mint attack;
wait_until(5s);
```

個別の遅延は合算され、後続の入力が必須です。対象の入力の直前に書いてください。初回入力には個別の遅延だけが適用されます。2回目以降に自動でタイミングを決める入力には`input_delay`または`swap_delay`も加わります。`attack:3`の中の入力も同様です。

例えば`swap_delay=60ms input_delay=20ms`の場合、初回入力後に控えのミントに`mint skill;`を指定すると、交代前に60 ms、スキル前に20 msが加わります。直前に`delay(30ms);`があれば交代前にさらに30 msが加わります。どちらの入力の前にもクールダウン、リソース、予約済みのヒットの状態が変わる可能性があります。

<a id="ending-a-run"></a>
### 実行の終了

どちらのモードでも全ターゲットを倒すと終了します。生き残ったターゲットがいる場合は設定したモードで終了時点が決まります。

- **`stop=time`**（既定値）では相対時間が`duration`に達すると行動中や待機中でも終了します。先に入力が尽きるとエラーになります。制限時間まで遅延効果を処理するには末尾に`while .time < .duration { wait(.duration - .time); }`を加えます。ループで絶対時間の待機中に生じる停止を補えます。
- **`stop=victory`** では`duration`を指定してもローテーションの終了時に正常終了します。最後の行動の硬直が終わるまで効果が発生します。遅れて命中する攻撃をさらに2秒間集計するには`wait(2s);`を加えます。

どちらのモードにも絶対時間の安全上限があり、既定値は3,600秒です。停止時間も含みます。この上限で打ち切られた試行は未完了です。

<a id="live-fields"></a>
## 戦闘中のフィールド

フィールドは先頭にドットを付けて読み取ります。読み取りのたびに、その時点までに発生するイベントを処理した後の状態を参照します。読み取りは状態を変更せず、乱数も消費しません。論理値は1か0、クールダウンとタイマーの単位は秒です。

<a id="global-fields"></a>
### グローバルフィールド

| フィールド | 値 |
| --- | --- |
| `.time` | 相対時間での戦闘経過秒数。 |
| `.duration` | 時間指定モードでは相対時間の制限、勝利モードでは絶対時間の安全上限。 |
| `.target.hp` | 行動が別のダミーを狙っている場合も`t0`の現在HP。 |
| `.actor.energy` | 出場キャラのエネルギー。潯の場合は端数も含みます。 |
| `.team.stamina`、`.team.staminamax` | 現在のスタミナと上限。どちらにも[共有スタミナ](#shared-stamina)の全項目が必要です。 |

<a id="character-fields"></a>
### キャラのフィールド

`name`をキャラIDに置き換えて`.mint.skill.ready`のように書きます。控えのキャラの状態も参照できます。

| フィールド | 値 |
| --- | --- |
| `.name.onfield` | 現在出場しているかどうか。 |
| `.name.hp`、`.name.hpmax`、`.name.hpratio` | 現在HP、実際の最大HP、最大HPに対する現在HPの割合。 |
| `.name.energy`、`.name.energymax` | 現在のエネルギーと上限。真紅は「反逆の闘志」、潯は「非閉合式時計」の値です。 |
| `.name.skill.ready`、`.name.burst.ready` | 現在の短押し技のクールダウン、リソース、モードの条件がそろっているかどうか。長押しには追加のストックが必要な場合があります。 |
| `.name.skill.cd`、`.name.burst.cd` | 選択中の技のクールダウンや一時的な使用制限が終わるまでの秒数。ストックがない場合は次の補充までの時間も含みます。0でもリソースやモードの条件を満たしていない場合があります。 |
| `.name.support.ready` | 次に交代可能なとき、最初の生存ダミーに対してサポートを発動できるかどうか。対象指定の交代では指定先に対して判定します。 |
| `.name.arc.ready` | 武器の次の発動が可能かどうか。装備に対応する調弧がなければ0。 |
| `.name.normal` | 次の通常攻撃の段数。新しい連撃は1から始まり、順序は現在の形態によって決まります。 |
| `.name.res.cycle` | 異能連環の連環値（整数）。 |

使用可否の確認は入力を選ぶ目安になります。実際に入力するまでの交代、硬直、状態変化などで実行できなくなる場合があります。例えば控えのキャラのスキルが使用可能でも、すぐに交代できるとは限りません。

<a id="character-specific-fields"></a>
### キャラ固有のフィールド

キャラIDの後に各フィールドを続けます。例えば明音凛の場合、`.akane.res.string`でポイント数、`.akane.cadenza.active`で状態の有無、`.akane.mods.cadenza`で残り時間を確認します。時間制の効果が未発動または終了している場合は0を返します。未知のフィールドはエラーになります。

| キャラ | `.res.<resource>` | `.<state>.active` | `.mods.<timer>` |
| --- | --- | --- | --- |
| アドレー | `karma` | `aiming`、`blessing` | `blessing` |
| 明音凛（`akane`） | `string` | `overtone`、`reverb`、`cadenza`、`anthem`、`perfect_pitch`、`a1`、`a4`、`r6` | `overtone`、`reverb`、`cadenza`、`anthem`、`a1`、`a4`、`r6` |
| 海月 | `crescendo` | `cadenza`、`crescendo` | `cadenza`、`crescendo` |
| 白蔵 | `words` | `domain` | `domain` |
| クロバネ | `malice` | `transformed`、`out_of_combat` | `skill_permission` |
| カオス | `crime` | `dread_echo` | — |
| ちぃちゃん | `grains`、`loans`、`skill_stocks` | `debt`、`surplus`、`market`、`hoarding`、`out_of_combat` | `market` |
| ダフォディール | `resonance`、`phantom_steps` | `eyes`、`phantom_handle` | `eyes`、`phantom_handle` |
| エドガー | `keys` | `finnegans_wake`、`out_of_combat` | `finnegans_wake` |
| イェルム | `connection`、`optical_illusion`、`consumed_stacks`、`on_the_line` | `aiming`、`power_e1`、`power_e2` | — |
| Exe | `frames`、`rating`、`echoes` | `shader_compile` | `shader_compile` |
| ファルディーヤ | — | `lilith`、`out_of_combat` | `lilith` |
| ハニア | `plot`、`harmony` | `hootie`、`paranormal_ace`、`symphony_token`、`out_of_combat` | `hootie`、`paranormal_ace`、`symphony_token` |
| ハソール | `power` | `emergency_delivery`、`out_of_combat` | — |
| 潯 | — | `rewind`、`time_stop` | `momentary_gaze` |
| イロヒ | `moon` | `dream`、`ivory_dream`、`horn_dream` | `dream` |
| 九原 | `bullets` | `aiming` | — |
| レクイエム | — | `ranged`、`melee` | — |
| リンコ | `modulation` | `oversync`、`xiaozhen` | `oversync` |
| ミント | — | `riposte_guard`、`attendance`、`crit_damage` | `riposte_guard`、`attendance`、`crit_damage` |
| ナナリ | — | `aiming`、`authority`、`underboss` | `authority`、`underboss` |
| ニーシャ | `scattered_thoughts`、`condensed_emotion`、`reforged_self`、`renewed_resolve` | `hyperempathy` | — |
| 早霧 | — | `defeat_bonus`、`team_atk` | `defeat_bonus`、`team_atk` |
| 真紅 | `fading_reason`、`crimson_judgment`、`menacing_gaze` | `menacing_gaze`、`surging_crimson` | `surging_crimson` |
| 翳 | — | `gnaw` | `gnaw` |
| 残虹 | `kindling` | `reality`、`illusion`、`enhanced_entry`、`enhanced_soulcross`、`bloodfeast`、`free_inferno`、`hunt`、`delusion`、`scorch_enhancement` | `illusion`、`free_inferno`、`hunt`、`delusion`、`scorch_enhancement` |
| 「零」 | — | `support_atk` | `support_atk` |

- イェルムの`connection`は電波が弱なら0、中なら1、強なら2です。`optical_illusion`と`consumed_stacks`は0～4、`on_the_line`は0～6です。
- Exeの`frames`と`rating`は正確なポイント数です。`echoes`は現在有効なデジタル残像の数です。
- 潯の刀の最終段は通常攻撃の6段目です。時間停止終了後まで連撃を続けないよう、入力の合間に`.hotori.time_stop.active`を確認してください。厳格モードでは交代禁止中に交代を試みると即座に失敗します。
- `.mint.riposte_guard.active`はスキルのリセットタイマーを追跡します。極限反撃の受付状態とは別です。
- `out_of_combat`は`onfield`とは独立して戦闘状態の変化を追跡します。
- 覚醒1の残虹の「狂狩」のような永続効果は、状態フラグで発動中かどうかを確認します。

<a id="set-statements"></a>
## set文

`set`では書き込み先の先頭にドットを付けません。書き込めるのは以下のパスだけです。開始時の値にはなるべく[初期パラメーター](#initial-parameters)を使ってください。

| 文 | 効果と制限 |
| --- | --- |
| `set lacrimosa.params.technique = rider;` | レクイエムの宣言後、ローテーション開始前に技を変更します。 |
| `set shinku.res.cycle = 100;` | 指定したチームメンバーの連環値を0～100の整数に設定します。控えでも使え、繰り越した端数は消えます。 |
| `set shinku.res.menacing_gaze = 8;` | スタック数を0～8の整数に設定します。覚醒4では上限が16になります。控えでの書き込みには覚醒3が必要です。 |
| `set target.t1.break_gauge = 5.5;` | [ブレイク](#break)の設定がそろった生存中かつ未ブレイクのターゲットのゲージを減らすか、現在値を維持します。 |
| `set target.t1.break_gauge = 0;` | ブレイクを発生させます。通常のチーム貢献度やその後の復帰処理も適用されます。 |

戦闘中の書き込みは、現在時刻の予約済みイベントを処理した後に行います。手動でゲージを変更するとブレイク効率は適用されず、ゲージを削った分はどのキャラの貢献にもなりません。予約済みの攻撃は残ります。

```nte
set shinku.res.cycle = min(100, .shinku.res.cycle + 25);
if .shinku.res.cycle == 100 { shinku attack; }
```

<a id="expressions-and-control-flow"></a>
## 式と制御フロー

<a id="variables-and-operators"></a>
### 変数と演算子

再代入する数値には`let`、定数には`const`を使います。どちらも宣言時に一度だけ式を評価します。例えば`let start = .time;`は現在時刻を保存します。ローテーション開始前の最上位の`const`は設定に属し、戦闘中のフィールドを参照できません。

ブロックごとにスコープがあります。代入は最も内側の同名変数を更新します。同じスコープでの再宣言や定数への代入はエラーになります。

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

演算子の優先順位は高い順に、単項演算子の`+`、`-`、`!`、続いて`* / %`、`+ -`、`< <= > >=`、`== !=`、`&&`、`||`です。優先順位が同じ二項演算子は左から順に結合します。括弧で順序を変更できます。0での除算と剰余演算はエラーです。

0は偽です。比較演算子と論理演算子は0か1を返します。`&&`と`||`は左辺で結果が決まると右辺を評価しません。条件やフラグには真偽値リテラルを使えます。数値変数や算術演算には数値が必要です。

| 関数 | 結果 |
| --- | --- |
| `min(a, b, ...)`、`max(a, b, ...)` | 1つ以上の数値の最小値または最大値。 |
| `clamp(x, low, high)` | `x`を両端を含む範囲内に収めます。`low <= high`が必要です。 |
| `abs(x)` | 絶対値。 |
| `floor(x)`、`ceil(x)` | それぞれ直下または直上の整数に丸めます。整数はそのままです。 |

<a id="conditions"></a>
### 条件分岐

`if`の後に、必要に応じて`else if`の分岐や`else`を追加します。最初に一致した分岐だけを実行します。この例では終結、スキル、通常攻撃の順に優先します。

```nte
if .mint.burst.ready { mint burst; }
else if .mint.skill.ready { mint skill; }
else { mint attack; }
```

<a id="loops"></a>
### ループ

| 形式 | 動作 |
| --- | --- |
| `repeat 3 { mint attack; }` | 繰り返し回数を開始時に1回だけ評価します。0以上の整数が必要です。 |
| `while .time < .duration { mint attack; }` | 毎回、実行前に条件を判定します。`stop=time`と組み合わせます。 |
| `for i in 0..3 { mint attack; }` | 0、1、2の順に実行します。3を含めるには`1..=3`を使います。 |
| `for let i=0; i<3; i=i+1 { mint attack; }` | 最初に1回だけ初期化し、毎回の実行前に条件を判定し、本体の実行後に更新します。 |

範囲の両端は符号付きの安全な整数です。読み取り専用のカウンターを導入する前に1回だけ評価します。増分は常に1で、逆順の範囲は空です。

`break`で最も内側のループを抜けます。`continue`は次の繰り返しに進み、3部構成の`for`では更新処理も行います。戦闘状態は繰り返しの間も維持されます。`while`のどの経路でも処理が先に進むようにしてください。フィールドを読むだけでは戦闘時間は進みません。

<a id="examples"></a>
## サンプル

<a id="wait-for-energy-and-switch"></a>
### エネルギーを待って交代する

潯は終結まであと1ポイントの状態で開始します。このスクリプトは自動回復を待ち、時間停止中だけ刀の攻撃を入力します。2人とも装備はありません。そのまま実行できます。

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
## ダメージ計算式

直撃ダメージ`D`はターゲットごとに1ヒットずつ計算します。

```math
D = B × M × C × F × R × S × Z × X
```

<a id="damage-factors"></a>
### ダメージの各係数

割合は小数で表します。`Σ`は適用される値の合計です。適用されない係数は1とします。

| 記号 | 値 |
| --- | --- |
| `B` · 基礎ダメージ | 技固有の基礎値がない場合は`Σ(ステータス × 倍率) + 固定加算ダメージ`。 |
| `ATK` · 攻撃力 | `(キャラの基礎攻撃力 + 武器の基礎攻撃力) × (1 + Σatk%) + Σ攻撃力の固定加算値`。 |
| `M` · ダメージ強化 | `1 + 汎用強化 + 対応するダメージタイプの強化 + 該当する攻撃分類の強化 + 召喚物強化 + その他の強化 − ダメージ低下`。適用条件を満たす強化だけを加算します。例えば汎用20%、属性30%、スキル40%、召喚物15%なら、スキルに分類される召喚物ダメージの倍率は`2.05倍`です。 |
| `C` · クリティカル | `1`または`1 + CD`。`CD`はクリティカルダメージのボーナスです。平均倍率は[クリティカルの配分](#crit-balance)を参照してください。 |
| `F` · 防御力 | `A / (A + 有効防御力)`。`A = 600 + 6 × 攻撃側のレベル`。 |
| 有効防御力 | `max(0, def − base_def × Σ防御力低下率) × (1 − min(1, Σ防御力無視率))`。 |
| `R` · 耐性 | `r = 対応する耐性 − 耐性低下 − 耐性無視 − スクリプトで指定した耐性貫通率`。`r ≥ 0`なら`max(0, 1 − r)`、`r < 0`なら`1 − r / (1 − r)`です。 |
| `S` · 浸染 | 対象となる魂・相の攻撃には`浸染の基礎倍率 × E`を適用します。基礎倍率は通常`1.2`です。浸染と覆紋はダメージを与えるキャラの現在の連環パワー（`CI`）を使い、`E = 1 + 0.2 × CI / (CI + 180)`とします。 |
| `Z` · 最終ダメージ | `1 + Σ最終ダメージボーナス`。 |
| `X` · 特殊効果 | そのヒットに適用される独立した倍率の積です。 |

**精神ダメージ**では`F = 1`とし、精神耐性を使います。**確定ダメージ**は`D = B × X`です。

**[異能連環](#esper-cycle)と[ブレイク](#break)** には別の式を使います。`L`はダメージ源のレベル、`Q = 1 + CI / 600`、`BI`はブレイクパワーです。

| ダメージ源 | 丸め前のダメージ |
| --- | --- |
| 創生 | `創生の基礎値(L) × Q × F × R`。コピーには専用の基礎値を使います。 |
| 濁燃1回 | `濁燃の基礎値(L) × Q × スタック数 × C × F × R × Z`。クリティカル率は50%、防御力無視は0です。 |
| 暗星 | `暗星の基礎値(L) × Q × R`。精神耐性を使います。 |
| 覆紋の追撃 | `元の攻撃で減ったHP × (覆紋の基礎倍率 × E − 1) × (1 + 追撃ボーナス)`。基礎倍率は通常`1.2`です。 |
| ブレイク（キャラごと） | `ブレイクの基礎値(L) × (1 + BI / 300 + ブレイクボーナス) × (元のmax_break_gauge / 3) × F × R × X` |

**合計ダメージ** = 全ターゲットへの`Σ 四捨五入(各ヒットのダメージ)`。残りHPを超えた分も含め、ヒットごとに小数点以下を四捨五入します。

**DPS** = `合計ダメージ / 経過秒数`。選択した[戦闘中の時計](#combat-clocks)を使います。

<a id="crit-balance"></a>
### クリティカルの配分

**Crit Value**（`CV = 2 × クリティカル率 + クリティカルダメージ`、単位はパーセントポイント）が同じなら、クリティカル率が100%に達するまでは**クリティカル率とクリティカルダメージを1対2**にするのが目安です。主力攻撃時のバフを含めた合計値で比較し、`add stats`には加算分だけを入力してください。

キャラのクリティカル率を使う攻撃の平均倍率は`1 + min(CR, 1) × CD`です。クリティカル率（`CR`）とクリティカルダメージのボーナス（`CD`）は小数で代入します。

| クリティカル率 | クリティカルダメージ | CV | 平均ダメージ倍率 |
| --- | --- | --- | --- |
| 25% | 250% | 300 | `1 + 0.25 × 2.50 = 1.625倍` |
| 75% | 150% | 300 | `1 + 0.75 × 1.50 = 2.125倍` |

クリティカル倍率を掛ける前のダメージが1,000なら、平均は順に**1,625**と**2,125**です。同じ300 CVでも、配分を整えた後者はこれらの攻撃で**平均30.77%多くのダメージ**を与えます。チームDPSの伸びは、これらの攻撃が総ダメージに占める割合で変わります。

<a id="grammar"></a>
## 文法

以下のEBNFは文の構造を示します。有効な項目と組み合わせは上の表を参照してください。引用符内はそのまま書く文字列、角括弧は省略可能な部分、波括弧は繰り返しを表します。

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
