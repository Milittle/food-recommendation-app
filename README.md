# 食物推荐App (Food Recommendation App)

基于Rust开发的智能食物推荐系统，采用Axum Web框架和PostgreSQL数据库。

## 当前状态

### ✅ 已完成
- [x] 项目基础架构搭建
- [x] 依赖配置 (Cargo.toml)
- [x] 目录结构设计
- [x] 基础Web服务器
- [x] 健康检查API
- [x] 项目编译验证

### 🚧 进行中
- [ ] 基础Web服务器运行验证

### 📋 待完成
- [ ] 数据库连接和表结构
- [ ] 用户注册和登录系统
- [ ] 食物管理功能
- [ ] 评价系统
- [ ] 推荐算法
- [ ] 缓存系统
- [ ] API文档

## 快速开始

### 环境要求
- Rust 1.75+
- Docker & Docker Compose
- PostgreSQL 14+
- Redis 7+

### 本地开发

1. 克隆项目
```bash
git clone <repository-url>
cd food-recommendation-app
```

2. 配置环境变量
```bash
cp .env.example .env
# 编辑 .env 文件，配置数据库连接等
```

3. 启动开发环境
```bash
# 启动数据库和Redis
docker-compose up postgres redis -d

# 运行开发服务器
cargo run --bin server
```

4. 验证服务器运行
```bash
curl http://localhost:3000/health
```

## 项目结构

```
src/
├── main.rs                 # 应用入口
├── config/                 # 配置管理
├── domain/                 # 领域模型
│   ├── entities/          # 实体
│   ├── value_objects/     # 值对象
│   └── repositories/      # 仓储接口
├── application/           # 应用层
│   ├── services/         # 服务
│   └── use_cases/        # 用例
├── infrastructure/       # 基础设施层
│   ├── database/         # 数据库
│   ├── cache/           # 缓存
│   └── recommendation_engine/  # 推荐算法
├── interfaces/           # 接口层
│   └── api/             # REST API
└── utils/               # 工具类
```

## API设计

### 健康检查
- `GET /health` - 服务器健康状态

### 计划中的API
- 用户管理: `/api/v1/users/*`
- 食物管理: `/api/v1/foods/*`
- 评价管理: `/api/v1/ratings/*`
- 推荐系统: `/api/v1/recommendations/*`

## 开发计划

遵循小步迭代的开发方式：

1. **阶段0**: 环境准备和基础架构 (当前阶段)
2. **阶段1**: 基础Web服务器 ✅
3. **阶段2**: 数据库和模型层
4. **阶段3**: 用户系统
5. **阶段4**: 食物管理
6. **阶段5**: 评价系统
7. **阶段6**: 基础推荐算法
8. **阶段7**: 缓存和性能优化
9. **阶段8**: 测试和文档
10. **阶段9**: 高级推荐算法
11. **阶段10**: 部署和监控

## 技术栈

- **Web框架**: Axum 0.7
- **数据库**: PostgreSQL + SQLx
- **缓存**: Redis
- **序列化**: Serde
- **异步运行时**: Tokio
- **认证**: JWT + bcrypt
- **日志**: tracing
- **测试**: 内置测试框架

## 贡献指南

1. Fork 项目
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 打开 Pull Request

## 许可证

MIT License - 详见 [LICENSE](LICENSE) 文件