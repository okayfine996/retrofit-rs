# Release Guide

## 🚀 自动发布到 crates.io

本项目配置了自动发布流程，当推送版本标签时会自动发布到 crates.io。

## 📋 前置准备

### 1. 获取 crates.io API Token

1. 访问 https://crates.io/settings/tokens
2. 点击 "New Token"
3. 设置 token 名称（如 "GitHub Actions"）
4. 复制生成的 token

### 2. 配置 GitHub Secret

1. 进入 GitHub 仓库的 Settings → Secrets and variables → Actions
2. 点击 "New repository secret"
3. 名称：`CARGO_REGISTRY_TOKEN`
4. 值：粘贴从 crates.io 获取的 token
5. 点击 "Add secret"

## 🔄 发布流程

### 自动发布（推荐）

1. **更新版本号**

   编辑以下文件中的版本号：
   ```toml
   # retrofit-rs-macros/Cargo.toml
   version = "0.1.0"  # 更新为新版本

   # retrofit-rs/Cargo.toml
   version = "0.1.0"  # 更新为新版本
   retrofit-rs-macros = { path = "../retrofit-rs-macros", version = "0.1.0" }  # 同步更新
   ```

2. **提交更改**

   ```bash
   git add .
   git commit -m "chore: bump version to 0.1.0"
   ```

3. **创建并推送标签**

   ```bash
   # 创建标签
   git tag v0.1.0

   # 推送标签（这会触发 CI 自动发布）
   git push origin v0.1.0
   ```

4. **等待 CI 完成**

   访问 GitHub Actions 页面查看发布进度：
   - 第一个 job (`build-rust`) 会运行测试和检查
   - 第二个 job (`publish-crates`) 会自动发布到 crates.io
   - GitHub Release 会自动创建，包含 CHANGELOG

### CI 发布流程说明

CI 会按以下顺序执行：

1. ✅ **代码检查** - fmt, clippy, tests
2. 📦 **发布 retrofit-rs-macros** - 宏包必须先发布
3. ⏳ **等待 60 秒** - 等待 crates.io 索引更新
4. 📦 **发布 retrofit-rs** - 主包
5. 📝 **创建 GitHub Release** - 自动生成 CHANGELOG

## 🛠️ 手动发布（备用）

如果需要手动发布（如 CI 失败）：

```bash
# 1. 发布宏包
cd retrofit-rs-macros
cargo publish

# 2. 等待 2-3 分钟

# 3. 发布主包
cd ../retrofit-rs
cargo publish
```

## 📌 版本命名规范

遵循 [Semantic Versioning](https://semver.org/)：

- `MAJOR.MINOR.PATCH` (如 `1.2.3`)
- `v` 前缀用于 git tag (如 `v1.2.3`)
- **MAJOR**: 不兼容的 API 变更
- **MINOR**: 向后兼容的功能新增
- **PATCH**: 向后兼容的问题修正

### 示例

```bash
# Bug 修复: 0.1.0 -> 0.1.1
git tag v0.1.1

# 新功能: 0.1.1 -> 0.2.0
git tag v0.2.0

# 破坏性变更: 0.2.0 -> 1.0.0
git tag v1.0.0
```

## 🔍 验证发布

发布成功后，验证包是否可用：

```bash
# 检查包是否在 crates.io 上
cargo search retrofit-rs

# 测试安装
cargo install retrofit-rs --dry-run
```

在新项目中测试：

```bash
cargo new test-retrofit
cd test-retrofit

# 添加依赖
cargo add retrofit-rs

# 测试编译
cargo check
```

## ⚠️ 常见问题

### 1. 发布失败："version already exists"

版本号已被使用，需要更新版本号后重新发布。crates.io 不允许覆盖已发布的版本。

### 2. 发布失败："no matching package named retrofit-rs-macros"

宏包还未发布或 crates.io 索引未更新。解决方法：
- 确保宏包已成功发布
- 等待更长时间（最多 5 分钟）
- 手动重试发布主包

### 3. CI 失败：CARGO_REGISTRY_TOKEN 未设置

检查 GitHub Secret 是否正确配置：
- Secret 名称必须是 `CARGO_REGISTRY_TOKEN`
- Token 必须有效且未过期
- 在 crates.io 上检查 token 权限

### 4. 如何撤销发布？

**crates.io 不支持删除已发布的版本**，但可以 yank（标记为不推荐）：

```bash
cargo yank --vers 0.1.0 retrofit-rs
cargo yank --vers 0.1.0 retrofit-rs-macros
```

Yank 后，现有项目仍可使用该版本，但新项目无法依赖该版本。

## 📊 发布检查清单

发布前确认：

- [ ] 所有测试通过 (`cargo test --workspace`)
- [ ] Clippy 检查通过 (`cargo clippy --workspace`)
- [ ] 代码已格式化 (`cargo fmt --all`)
- [ ] CHANGELOG.md 已更新（CI 会自动生成）
- [ ] README.md 中的版本号已更新
- [ ] 版本号已在两个 Cargo.toml 中同步更新
- [ ] 已在本地测试示例 (`cargo run -p retrofit-rs-examples --example github`)
- [ ] Git 标签格式正确 (`v0.1.0`)
- [ ] CARGO_REGISTRY_TOKEN 已在 GitHub Secrets 中配置

## 🎯 发布后

1. **公告发布**
   - 在 GitHub Release 页面查看自动生成的 release notes
   - 可以编辑 release notes 添加更多说明

2. **更新文档**
   - 确认 docs.rs 文档已自动生成
   - 访问 https://docs.rs/retrofit-rs

3. **监控**
   - 检查 crates.io 上的下载数
   - 关注 GitHub Issues 中的用户反馈

## 📚 相关链接

- [crates.io](https://crates.io/)
- [docs.rs](https://docs.rs/)
- [Semantic Versioning](https://semver.org/)
- [Cargo Publishing Guide](https://doc.rust-lang.org/cargo/reference/publishing.html)
