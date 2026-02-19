# Chinese calendar

一个简单的 Rust 命令行工具，用于显示农历日期。

## 功能

- 将公历日期转换为农历日期
- 显示农历日期、干支年、生肖
- 支持显示今日或指定日期
- 支持详细模式（显示时分秒）

## 安装

```bash
# 从源码构建
cargo install --path .
```

构建完成后，可执行文件位于 `~/.cargo/bin/ccal`。

## 使用方法

### 显示今日农历日期

```bash
# 使用可执行文件
ccal

# 或使用 cargo run
cargo run --release
```

### 显示今日农历日期（详细模式，包含时分秒）

```bash
ccal --verbose
```

输出示例：

```
公历 2026 年 2 月 19 日
农历正月初三日 干支丙午 马年 22:43:19
```

### 指定公历日期

```bash
# 使用长选项
ccal --year 2024 --month 6 --day 15

# 使用短选项
ccal -y 2024 -m 6 -d 15
```

输出示例：

```
公历 2024 年 6 月 15 日
农历五月初十日 干支甲辰 龙年
```

### 命令行选项

| 选项                  | 说明                         |
| --------------------- | ---------------------------- |
| `-y, --year <YEAR>`   | 公历年份（不指定则使用今天） |
| `-m, --month <MONTH>` | 公历月份（不指定则使用今天） |
| `-d, --day <DAY>`     | 公历日期（不指定则使用今天） |
| `--verbose`           | 显示详细信息（包含时分秒）   |
| `-h, --help`          | 打印帮助信息                 |
| `completions`         | 生成 shell 补全脚本          |

## Shell 补全

### Fish

```bash
# 生成补全脚本到 fish 补全目录
ccal completions --shell fish > ~/.config/fish/completions/ccal.fish
```

支持的 shell 类型：`bash`, `elvish`, `fish`, `powershell`, `zsh`

## 输出说明

农历日期输出包含以下信息：

- **农历月日**：如「正月初三」、「五月廿五」
- **干支年**：如「甲辰」、「丙午」
- **生肖**：如「龙年」、「马年」
- **时分秒**（`--verbose` 模式）：24 小时制时间

## 支持范围

- 公历 1900 年至 2100 年

## 开发

```bash
# 运行测试
cargo test

# 代码格式化
cargo fmt

# 代码规范检查
cargo clippy

# 构建发布版本
cargo build --release
```

## 数据来源

- 农历计算算法参考 Python [zhDateTime](https://github.com/EillesWan/zhDateTime) 库
- 农历数据来自香港天文台公历农历对照表 (1900-2100 年)
- 符合《中华人民共和国国家标准 GB/T 33661—2017〈农历的编算和颁行〉》

## 许可证

本项目与参考库 zhDateTime 保持一致，采用 **木兰宽松许可证 第 2 版** (Mulan PSL v2)。
