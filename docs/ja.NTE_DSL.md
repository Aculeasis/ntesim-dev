# NTE DSL リファレンス

`.nte`スクリプトには、チーム編成、装備、ターゲット、戦闘中の行動を記述します。各試行は同じ設定から始まり、その試行の戦闘状況に応じてローテーションを実行します。

<a id="quick-start"></a>
## クイックスタート

Studioで次のスクリプトを実行し、5秒間のローテーションを試してみましょう。真紅は装備なし、エネルギー満タンで戦闘を開始します。スキルが使えるたびに発動し、合間に通常攻撃を挟みます。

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

`duration=5`を指定すると、行動の途中でも戦闘時間が5秒に達した時点でシミュレーションが終了します。ちょうど5回攻撃したい場合は、`options stop=victory iteration=1;`を使い、ループを`shinku attack:5;`に置き換えてください。

| 目的 | 参照先 |
| --- | --- |
| 実行時間、試行回数、初期スタミナを設定する | [オプション](#options) |
| ビルドや初期リソースを設定する | [キャラと装備](#characters-and-equipment) · [追加ステータス](#additional-stats) |
| ダミー、被弾、行動中断を追加する | [ターゲット](#targets) · [シナリオイベント](#scenario-events) |
| 交代、照準、長押し、回避を行う | [ローテーション](#rotation) · [行動パラメーター](#action-parameters) |
| 次の入力のタイミングを調整する、エネルギーを待つ | [時間と待機](#time-and-waiting) |
| 戦闘状態を参照・変更する | [戦闘中のフィールド](#live-fields) · [set文](#set-statements) |
| 条件分岐やループを書く | [式と制御フロー](#expressions-and-control-flow) |
| チームのローテーションを試す、構文を確認する | [サンプル](#examples) · [文法](#grammar) |

<a id="script-structure"></a>
## スクリプトの構成

1. 最初に`options`文を1つ書きます。オプションには算術式やリテラルを使えます。
2. 異なるキャラを1～4人、ターゲットを1体以上宣言し、`active`で最初に出場するキャラを1人指定します。装備の追加やキャラの選択は、そのキャラの宣言後に行います。シナリオイベントは、参照するキャラとターゲットの宣言後に記述します。
3. ローテーションを書きます。最初の行動、待機、`let`、制御文、戦闘状態への書き込みのいずれかで初期設定が終了します。ローテーション中には編成などの宣言を追加できません。

初期設定で`const`を使うと、後続の宣言やローテーションで同じ数値を参照できます。以下では短いコード片を使います。そのまま実行できるスクリプトは[クイックスタート](#quick-start)と[サンプル](#examples)にあります。

```nte
const extra_atk = 0.1;
mint char lvl=80/80 awakening=[1,3] talent=8;
mint add stats atk%=0.2+extra_atk;  # Adds 30% of base ATK
```

タイトルも共有するには、最初の文の前に`#@name="Akane Rin · Stain / Blackbird / Elyms / Linko"`のようなコメントを1行で書きます。Studioはこの任意のコメントを読み取り、名前の変更時に更新します。タイトルか鉛筆アイコンをクリックすると名前を変更できます。コメントがない場合、独自のタイトルはブラウザ内だけに保存され、新しく貼り付けたスクリプトにはチーム編成から名前が付きます。

<a id="names-and-values"></a>
### 名前と値

- 宣言、行動、代入、呼び出しの末尾には`;`を付けます。ブロックは`{`と`}`で囲みます。空白と改行でトークンを区切ります。`#`と`//`はどちらも行コメントの開始記号です。
- 名前の大文字と小文字は区別されます。`akane`、`fork_door`、`streetboxer`などのスクリプトIDは引用符なしで書きます。Studioのコード選択画面で各キャラ、武器、セットの正確な表記を確認できます。文字列で選択する場合は`sync="akane"`のように引用符で囲みます。
- 宣言のフィールドは空白、角括弧内の項目はカンマで区切ります。各キーは1つの宣言につき1回だけ書けます。未知の名前や重複したキーはエラーになります。
- `%`は**キー**に付け、値は割合で書きます。`resist%=0.2`は耐性を20%に設定し、`atk%=0.2`は基礎攻撃力の20%を加算し、`atk=200`は攻撃力を固定値で200加算します。
- 時間の既定単位は秒です。`0.2`、`0.2s`、`200ms`、`200000us`はいずれも同じ長さです。マイクロ秒に換算した値が整数になるように指定します。
- 算術演算は厳密に行われ、`0.1+0.2 == 0.3`は真になります。浮動小数点演算なら整数に丸められる値でも、端数があれば整数フィールドでは使えません。数値リテラルは最大1,000桁、既約分数は分子・分母それぞれ最大4,096ビットです。安全な整数の絶対値の上限は9,007,199,254,740,991です。

<a id="options"></a>
## オプション

```nte
options duration=120 iteration=1000 seed=42 input_delay=20ms swap_delay=60ms;
```

| フィールド | 既定値 | 意味 |
| --- | --- | --- |
| `strict` | `true` | `false`にすると、対応する理由で入力できない場合に[待機またはスキップして警告を記録](#when-an-input-fails)します。また、[クリティカル率が100%を超える設定](#crit-rate-above-100)も許可します。 |
| `stop` | `time` | `time`では、ターゲットが生き残ったまま[ローテーションが制限時間より早く終わる](#ending-a-run)と失敗します。`victory`を指定すると、ターゲットの全滅またはローテーション終了まで実行します。 |
| `duration` | `time`では必須 | 正の相対戦闘時間。全ターゲットを倒すと早く終了することがあります。 |
| `iteration` | `1000` | Studioでの試行回数を正の整数で指定します。CLIの`run-script`はスクリプトのシードで1回だけ実行します。 |
| `seed` | `42` | 0以上の安全な整数。このシードから始め、試行ごとに1ずつ増やします。 |
| `puka` | 省略 | プカ特訓のレベル（0～20の整数）。チーム全員に適用されます。設定画面で空欄にすると省略できます。`0`を明示するとボーナスは付きません。 |
| `crit` | `random` | `random`は対象となる行動のヒットごとにクリティカル判定を行い、`fixed`はそれらを非クリティカルに固定します。濁燃はどちらでもダメージ発生ごとに50%の確率でクリティカルになります。 |
| `workers` | 自動 | Studioの新規実行では`0`で自動選択、`1`～`128`で集計用を含むワーカー数を指定します。再開時は1つだけ使います。 |
| `input_delay` | `0` | 初回入力後、通常の各入力の前に加える0以上の遅延。 |
| `swap_delay` | `0` | 初回入力後、明示的な交代と自動交代のそれぞれの前に加える0以上の遅延。 |

2種類の時間、終了時の効果、遅延の加算方法は[時間と待機](#time-and-waiting)を参照してください。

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

スタミナを消費するたびにワールド時間で2秒間、回復が止まります。交代しても上限までは回復が続きます。スタミナを消費する回避にはキャラごとに0.9秒のクールダウンがあります。キャラの効果で回復が変化することもあります。受け付けられなかった入力ではスタミナを消費せず、回復タイマーも変わりません。設定を省略すると、スタミナの計算が不要な行動だけが使えます。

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
| 「零」 | `gender` | 戦闘全体で`male`（既定値）または`female`を使います。`zero char lvl=80/80 gender=female awakening=6 talent=9,10,10,8;`と書くか、`+params`に`gender=female`を指定します。どちらも同じ`zero`コマンドと編成枠を使います。選択によって通常攻撃とサポートスキルのヒット内容や入力タイミングが変わります。 |

<a id="weapons-and-cartridges"></a>
### 武器と駆動コア

- `add weapon=...`で装備可能な武器を1つ装備します。ミキシング段階は`refine=1`から`refine=5`のいずれかを指定します。任意項目`lvl=current/cap`の既定値は`80/80`です。
- 思考ニャン（`fork_mamen`）を使う場合は武器の行に`fons`を追加します。パッシブ発動時に0以上の安全な整数が必要です。0スタックなら`fons=0`と書きます。
- `add cartridge=... count=...`で同じセットの駆動コアを1～4点装備します。自動適用されるのは宣言した2点・4点セットの効果だけです。ギアと駆動ブロックのステータスは`add stats`で指定します。配置と特化はシミュレーションの対象外です。

<a id="additional-stats"></a>
## 追加ステータス

`add stats`を複数行書くと値が加算されます。すべて0以上で指定してください。省略したキーの加算分は0で、固有ステータスや装備分はそのまま残ります。

| キー | 加算内容 |
| --- | --- |
| `hp`、`atk`、`def` | 固定値。 |
| `hp%`、`atk%`、`def%` | 基礎値に対する割合。合計 = 基礎値 × (1 + 割合の合計) + 固定値の合計。 |
| `cr%`、`cd%` | クリティカル率とクリティカルダメージのボーナス。`cr%=0.3`はクリティカル率を30ポイント加算します。 |
| `dmg%` | 汎用ダメージ強化。対象となる物理・精神ダメージにも適用されます。確定ダメージには適用されません。 |
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%` | 一致する異能のヒットで`dmg%`に加算するボーナス。遅延ヒットや控えからのヒットも含みます。 |
| `mental%` | 精神ダメージ専用のボーナス。魂異能とは別に扱います。 |
| `ci`、`bi` | 連環パワーとブレイクパワーの固定値。割合指定には対応していません。 |
| `ce%` | 対象となるエネルギー獲得の倍率に加算するチャージ効率。 |
| `heal%` | 治療アップ。回復のたびに回復役の値を参照します。 |
| `shield%` | シールド付与量ボーナス。付与時の値を参照し、既存のシールドの耐久値は変わりません。 |

<a id="crit-rate-above-100"></a>
### クリティカル率が100%を超える場合

`crit=random`の厳格モードでは、戦闘前のクリティカル率の合計を100%以下にする必要があります。100%を超える場合は`strict=false`を指定してください。どちらのモードでも、戦闘中のボーナスで100%を超えることがあります。クリティカル率が100%以上のヒットは乱数を消費せず、必ず通常どおりのクリティカルダメージを与えます。

緩和モードで`crit=random`を使う場合は、進捗バーの下の通知欄を開くと、クリティカル率が100%を超えたキャラを確認できます。お知らせのみの場合は緑色、ローテーションに関する警告がある場合は黄色で表示されます。Studioは完了した試行をキャラごとに集計し、次の値を表示します。

- クリティカル率が100%を超えたヒット数と、キャラのクリティカル率を使う全ヒットに占める割合。ターゲットごとに1ヒットと数え、確率が固定のヒットとクリティカルが発生しないヒットは除きます。
- 該当ヒットのダメージがキャラの総ダメージに占める割合。
- 該当ヒットだけを対象とした超過分の最小値、平均値、最大値。クリティカル率が112%なら超過分は12ポイントです。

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
| `anima%`、`chaos%`、`cosmos%`、`incantation%`、`lakshana%`、`psyche%` | `resist%` | 指定した異能の耐性を共通値から変更します。 |
| `mental%` | `resist%` | 直接与える精神ダメージと通常の暗星に対する耐性。`psyche%`とは独立しています。 |
| `lvl` | `80` | ターゲットのレベルを整数で指定します。防御適用前のダメージから被ダメージを計算する場合は正の値が必要です。 |
| `original_atk` | 省略 | 初期攻撃力。0以上の整数。ハニアが暗星による抽出でこの値を使う場合は必須です。 |
| `boss` | `false` | ボス判定を行う効果でボスとして扱います。 |
| `control_immune` | `boss` | 行動制限を無効にし、制限の成功を条件とする効果も防ぎます。行動制限が効くボスには`boss=true control_immune=false`を指定します。 |

2つのフラグには`true`または`false`を指定します。対象になり得るダミーはすべて射程内にいます。実際に命中する相手は、選択した[照準対象](#aim-and-switching)と各スキルの対象数などの制限で決まります。ターゲットに攻撃力を設定しただけでは被弾は発生しません。

<a id="break"></a>
### ブレイク

ゲージのないダミーではブレイク関連の項目を省略します。満タンで開始するには、`break_gauge=30 broken_duration=3s`のように`break_gauge`と`broken_duration`を指定します。`max_break_gauge`の既定値は`break_gauge`です。ゲージが一部減った状態や空の状態で始める場合は最大値を明示してください。ゲージには端数も正確に指定できます。最大値と持続時間は正の値、現在値は0以上かつ最大値以下にします。

ブレイク可能なターゲットに濁燃と暗星が重なり失諧が発動する場合は、`discord_fraction%`を`(0, 1]`の範囲で指定してください。共通の既定値はありません。発動するたびに、元のゲージ最大値に指定の割合を掛け、ターゲットが受けるブレイクの効率で補正した分だけゲージが減ります。最大30で残り15、効率が通常なら、`discord_fraction%=0.1`で3減って残り12になります。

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

行動リストごとにキャラ名を1回書きます。カンマで区切ると、そのキャラの入力を左から順に実行します。`:N`を付けると直前の入力だけを繰り返します。回数を計算で求める場合は[ループ](#loops)を使います。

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

<a id="aim-and-switching"></a>
### 照準と交代

- `active mint;`で交代を発生させずに最初の出場キャラを選びます。控えキャラの行動を指定すると先にそのキャラに交代します。
- 再出場するには、控えで[絶対時間](#combat-clocks)の900 msを過ごす必要があります。演出や時間停止もこのクールダウンに含まれます。レクイエムはコピーした変身の終了も待つ必要があります。ほかの出場可能なキャラには、現在の行動が交代を受け付けた時点で交代できます。
- 明示的な交代でも自動交代でも、`swap_delay`後の入力時に次のキャラが出場できるかを確認します。厳格モードでは復帰が早すぎると実行が停止します。交代前の`delay(...)`でタイミングを調整してください。
- 厳格モードで出場中のキャラに`swap`を明示すると、入力時にエラーで停止します。必要な場合だけ交代するには`if !.mint.onfield { mint swap; }`を使います。時間を進めたい場合は`wait(200ms);`に希望の待機時間を指定してください。
- 条件を満たす交代ではサポートスキルが自動発動します。`.mint.support.ready`で発動可能か確認できます。`swap`を明示すると、交代後の状態を調べてから次の入力を選べます。
- ゲーム内でモーション中の交代時に自動で出ることがある通常攻撃は、シミュレーターでは省略します。ローテーションの合間に攻撃を挟むには`daffodil swap; daffodil attack;`と書きます。
- `target=t1`にはダミーIDを引用符なしで指定します。指定したIDがその入力の対象になり、実行されない分岐内でも存在するIDが必要です。範囲攻撃は条件を満たす他のターゲットにも命中します。
- `target`を省略すると、各入力の遅延後に生存しているダミーのうち宣言順で最初の1体を狙います。交代や連続攻撃でも毎回選び直します。すでに対象が確定したヒットの狙いは変わりません。全滅すると戦闘が終了します。
- `mint swap[target=t1];`は交代と、それに伴うサポートや連環の対象を指定します。`mint attack[target=t1];`は必要な自動交代の後に行う攻撃の対象を指定します。どちらも以降の入力の既定対象は変わりません。

<a id="action-parameters"></a>
### 行動パラメーター

行動名の後、繰り返し回数の前にパラメーターを書きます。角括弧内ではカンマで区切ります。フラグには`true`、`false`、または評価結果がちょうど0か1になる式を使えます。任意フラグの既定値は偽です。キャラと技が対応している項目だけを指定できます。

| パラメーター | 用途 |
| --- | --- |
| `target=t1` | [照準対象](#aim-and-switching)を選択します。 |
| `after=300ms` | [プレイヤーの直前の入力](#input-windows)からちょうど300 ms後にこのボタンを押します。 |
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

通常の入力では`hold`を省略します。長押し時間はプレイヤーが秒単位で指定します。次の入力までの時間は技や現在の状態にも左右されます。

| キャラ | 記述例とルール |
| --- | --- |
| ちぃちゃん | `attack`は通常攻撃、`attack[hold=0]`は「粗穀」の短押しです。`attack[hold=200ms]`では通常攻撃から長押しの「粗穀」に派生できます。`skill[hold=10s,stocks=3]`は「満倉」用に3回目のストックを確保します。 |
| ダフォディール | `attack[hold=0]`でも長押し通常攻撃になります。前方回避では通常攻撃を一時中断でき、後方回避ではキャンセルします。 |
| カオス | コンボ外から「ジャッジメント」を出すには`attack[hold=1s]`を使います。これより短く0より長い長押しには有効なコンボか派生の受付時間が必要です。 |
| ハニア | `attack[hold=200ms]`で「超異能課魔法砲」を選びます。これより短い入力は短押しです。 |
| Exe | 通常攻撃の長押し受付中に`attack[hold=50ms]`を入力すると「深層ハック」を発動できます。 |
| ハソール | `attack[hold=1.5s,launchable=false,landing=3s,height_bonus%=0.5]`で落下ルートを選びます。スタミナの設定が必要です。 |
| ニーシャ | 「ぐるぐる思考」が100のとき、`skill:4`で「超共感」を発動し、「恐怖具現」を3段目まで使います。「感情凝縮」が残っていれば、`attack[hold=200ms]`で「チェックメイト」を発動できます。 |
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

ボタンを押す順に書きます。シミュレーターは回避方向や長押し時間も考慮し、次の入力を受け付ける最も早い時点で移行します。例えば`lacrimosa skill, attack;`は`rider`使用時の叩きつけ追撃を予約し、`blackbird attack, attack[hold=200ms];`は長押しへの派生を選びます。

攻撃、スキル、終結のタイミングを自動で決める場合、現在のモーションに残っている直接ヒットと効果の発生を待ち、その後の硬直を省略できます。独立した飛び道具、フィールド、継続ダメージはそれぞれの時間軸で進みます。ジャンプや回避では後続のヒットが途切れることがあります。通常の短押しスキルは、交代制限がなければ[交代](#aim-and-switching)後も控えで続行できます。

直後の入力を選ぶ条件は、移行できる各時点で評価します。途中のイベントで選択が変わる場合があります。明示的な待機、状態への書き込み（変数の宣言や代入を含む）、参照のみの場合は通常の行動終了を待ちます。移行タイミングが不明な場合も同様です。

<a id="exact-presses"></a>
#### 入力時刻の指定

次のボタンに`after`を付け、プレイヤーの直前の入力からの間隔を戦闘の絶対時間で指定します。時刻指定のある次の入力がすぐに選ばれた場合、その引数は直前の入力時に評価されます。例えば残虹の長押し通常攻撃は2段構成です。2段目に入っても、間隔の計測をやり直したり、選択済みの入力を再評価したりしません。

| ローテーション | 結果 |
| --- | --- |
| `nanally skill, burst;` | スキルのヒットと効果が発生してから終結を使います。 |
| `nanally skill, burst[after=0ms];` | 同じ時刻に、発生時刻を迎えたイベントを処理してから終結を試みます。 |
| `nanally skill, burst[after=300ms];` | スキル入力のちょうど300 ms後に終結を試みます。 |
| `nanally skill; delay(300ms); nanally burst;` | 自動で決まる移行時刻に300 msを加えます。 |
| `nanally skill; wait(0); nanally burst;` | スキルの通常の硬直が終わるまで待ちます。 |

使用可能な終結は、同じキャラの攻撃やスキルに割り込めます。イェルムの2回目と3回目のスキルも対象です。中断されたモーションに紐づく今後のヒットと効果は失われます。すでに確定した消費やダメージは残ります。ほかの入力にはそれぞれの受付条件があります。受付開始前の入力は指定時刻に失敗します。

間隔は0以上で、マイクロ秒単位まで指定できます。時刻を指定した入力では、`input_delay`や`swap_delay`の代わりにこの間隔を使います。控えキャラの場合は自動交代に間隔を適用し、続く技は通常のタイミングで入力します。時刻指定には直前の入力が必要です。過去の時刻は指定できず、同じボタンに`delay()`を併用することもできません。

<a id="when-an-input-fails"></a>
### 入力が失敗する場合

実際の入力判定は交代、遅延、同時刻のイベントを処理した後に行います。既定ではエネルギー不足、クールダウン中、移行不可の場合にその入力で実行が停止します。診断には試みた入力と戦闘の絶対時間が表示されます。相対時間が異なる場合は両方を表示します。クールダウンや硬直のエラーでは残り秒数、エネルギーやスタミナのエラーでは現在量、消費量、不足量を確認できます。厳格モードでは自動で再試行しません。[使用可否を確認](#live-fields)して別の行動を選ぶか、必要な処理が分かっている場合は待機を明示してください。未対応の組み合わせやダメージ効果に必要な入力の不足も診断に表示されます。失敗または未完了の実行結果は比較に使えません。

Studioで **行動不可時の処理** を **緩和** に設定するか、スクリプトに`options duration=120 strict=false;`と書きます。設定はスクリプトに保存されます。実行中に通常の入力ができなかった場合は警告を記録し、次のルールで処理します。

- スキル、終結、回避、交代のクールダウンや、終了時刻が分かる硬直や交代制限の解除、時間によるストック補充、予測できるスタミナ回復を待ちます。待機後にその時点の状態で入力を再判定します。待機中も時間は進み、ヒットや効果は通常どおり発生します。設定した入力遅延は一度だけ適用します。
- 自動回復や発生予定の戦闘イベントで必要なエネルギーを確保できる場合は待機し、それ以外はスキップします。潯のスキルと終結に使う「非閉合式時計」、真紅の初回の終結に使う「反逆の闘志」も終結ゲージとして扱います。
- 重複した交代、使用権がない行動、構えの回数上限に達した行動、回復の見通しがないリソース不足はスキップします。例えばクロバネのスキル使用権が切れた場合や、真紅の「正気の境目」が不足している場合です。拒否された入力では何も消費しません。すでに完了した交代は維持されます。

`after`で時刻を指定した入力、未対応の行動、無効なパラメーター、実行上限、[ローテーションの早期終了](#ending-a-run)には通常のエラー規則が適用されます。すべての行動がスキップされてもループ内で時間が進むようにしてください。

進捗バーの下の黄色い帯を展開すると、該当する試行、待機時間、スキップした入力、キャラと原因の組み合わせごとに最大5行のソースを確認できます。上部の平均値は完了した全試行が対象です。キャラごとの平均待機時間は該当する試行のみが対象です。リプレイのイベントログには個々の入力が表示されます。

<a id="time-and-waiting"></a>
## 時間と待機

<a id="combat-clocks"></a>
### 戦闘中の時計

**相対時間**は戦闘の進行を示します。通常の終結演出中と潯の時間停止中は進みません。**絶対時間**はこれらの停止時間も含めたシミュレーションの経過時間です。

| 入力・値 | 時計 | 停止中の扱い |
| --- | --- | --- |
| `.time`、`duration`（`stop=time`の場合） | 相対 | 経過時間も制限時間までのカウントも止まります。 |
| `wait`、`wait_until`、入力遅延、キャラの再出場クールダウン | 絶対 | 時間は引き続き経過します。 |
| `incoming`、`hurt every`、`dummy` | ワールド | ワールドが動き出すまで残り時間を維持します。 |
| `interrupt`、`combat` | 絶対 | 予定した時刻に発生します。 |
| `.duration`（`stop=victory`の場合） | 絶対 | `duration`の指定にかかわらず、独立した安全上限を返します。 |

例えば2秒間の演出が入ると、`wait_until(10s);`は`.time`が8秒の時点で終了することがあります。戦闘の進行に応じた判断には`.time`を使ってください。StudioのDPS計算は既定で相対時間を使います。停止時間も含めるには結果画面で「絶対」を選びます。

リプレイで「相対」を選ぶと、再生時や再生位置の移動時に停止区間を飛ばします。ヒットはすべて集計されます。停止中の様子を見るには「絶対」に切り替えてください。どちらの時計でもイベント単位で移動できます。

<a id="delays-and-waits"></a>
### 遅延と待機

| 文 | 用途 |
| --- | --- |
| `delay(20ms);` | 自動で決まる移行時刻の20 ms後に次のボタンを押します。前の行動が続いている場合もあります。 |
| `wait(0.5);` | 行動が通常どおり完了してから0.5秒間待機します。 |
| `wait_until(10s);` | 絶対時間が10秒に達するまで待機します。すでに過ぎていればすぐに進みます。 |
| `wait_for_energy(60);` | 出場キャラのエネルギーが60以上になるまで待ちます。閾値は0以上、上限以下の整数で指定します。 |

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

エネルギー待機は自動回復も含めた実際の獲得量を追跡します。確認するのは閾値だけなので、クールダウンなどの条件で次の行動が使えない場合があります。制限時間までに閾値に届かなければ実行は未完了になります。

<a id="ending-a-run"></a>
### 実行の終了

- `stop=time`（既定値）では、全ターゲットを倒さない限り、相対時間で`duration`に達するまでローテーションを続けてください。先に入力が尽きるとその時点で失敗し、残り時間が表示されます。遅延効果を制限時間まで処理するには、最後に`while .time < .duration { wait(.duration - .time); }`を書きます。このループは絶対時間での待機中に発生する一時停止を考慮します。行動や通常の待機の途中でも制限時間で停止し、それより後の入力やヒットは集計しません。
- `stop=victory`では、全ターゲットの撃破かローテーションの終了で実行が正常に完了します。最後の入力の完了まで、または末尾の待機中にも効果が発生します。遅延ヒットをさらに2秒分含めるには`wait(2s);`を追加します。スクリプトに`duration`を書いてもこの終了時点は変わりません。
- 別に設けられた絶対時間の安全上限は既定で3,600秒です。時間停止中もこの上限までの時間は減ります。上限によって打ち切られた実行は未完了です。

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
| `.name.energy`、`.name.energymax` | 現在のエネルギーと上限。真紅の場合は「反逆の闘志」を指します。 |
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
| イェルム | `connection`、`optical_illusion`、`consumed_stacks`、`on_the_line` | `power_e1`、`power_e2` | — |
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

`let`は変更可能な数値を宣言し、`const`は宣言時に数値を固定します。各ブロックには独自のスコープがあります。代入すると最も内側で定義された同名の変数が更新されます。同じスコープでの再宣言や定数への代入はエラーです。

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

wait_for_energy(120);
hotori burst;
while .hotori.time_stop.active {
    hotori attack;
}
mint swap, skill, attack:3;
```

<a id="studio-team-rotations"></a>
### Studioのチームローテーション

以下のスクリプトはStudioのチーム一覧からそのまま実行できます。

- [明音凛 · 浸染](../presets/studio/akane-stain.nte)はリンコの連携相手を選び、終結のたびに通常攻撃の一連のコンボを3回繰り返します。
- [潯 · 創生](../presets/studio/hotori-blossom.nte)はチームのローテーションを繰り返しながら刀の入力受付時間を活用します。
- [ちぃちゃん · 充蓄](../presets/studio/chiz-charge.nte)は交代前にスキルのストックと連環値を確認します。
- [Exe · 暗星](../presets/studio/exe-nova.nte)は通常攻撃から短い長押しに派生し、方程式展開を確認します。
- [残虹 · ブレイク](../presets/studio/zankou-break.nte)は強化版の離魂錯を待ち、消費なしで終結を使えるか確認します。

<a id="grammar"></a>
## 文法

以下のEBNFは文の構造を示します。使えるフィールド名、必須の値、組み合わせは上の表を参照してください。引用符内のトークンはそのまま記述し、角括弧は省略可能な部分、波括弧は繰り返しを表します。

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
