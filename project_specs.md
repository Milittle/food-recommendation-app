# 食物推荐App - Rust项目设计说明书

## 1. 项目概述

### 1.1 项目目标
开发一个基于Rust的智能食物推荐应用，根据用户偏好、历史记录和当前环境提供个性化的食物推荐。

### 1.2 核心功能
- 用户偏好管理和设置
- 基于多种因素的智能推荐算法
- 食物信息管理（名称、描述、营养信息、标签等）
- 用户评价和反馈系统
- 推荐历史记录

## 2. 系统架构设计

### 2.1 整体架构
```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Web Frontend  │    │  Mobile App     │    │   CLI Client    │
└────────┬────────┘    └────────┬────────┘    └────────┬────────┘
         │                      │                      │
         └──────────────────────┼──────────────────────┘
                                │
                    ┌───────────▼───────────┐
                    │     REST API          │
                    │   (Axum Web Server)   │
                    └───────────┬───────────┘
                                │
                    ┌───────────▼───────────┐
                    │   Business Logic      │
                    │ (Domain & Application)│
                    └───────────┬───────────┘
                                │
                    ┌───────────▼───────────┐
                    │    Data Layer         │
                    │  (Database + Cache)   │
                    └───────────────────────┘
```

### 2.2 技术栈选择
- **Web框架**: Axum (高性能异步Web框架)
- **数据库**: PostgreSQL + Redis (主数据库 + 缓存)
- **ORM**: SQLx (类型安全的SQL库)
- **序列化**: Serde
- **异步运行时**: Tokio
- **配置管理**: config crate
- **日志**: tracing + tracing-subscriber
- **推荐算法**: 自定义实现基于协同过滤和内容过滤的混合算法

## 3. 项目结构设计

```
food-recommendation-app/
├── Cargo.toml
├── README.md
├── .env.example
├── docker-compose.yml
├── migrations/
│   ├── 001_create_users.sql
│   ├── 002_create_foods.sql
│   ├── 003_create_ratings.sql
│   └── 004_create_recommendations.sql
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config/
│   │   ├── mod.rs
│   │   └── app_config.rs
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── entities/
│   │   │   ├── mod.rs
│   │   │   ├── user.rs
│   │   │   ├── food.rs
│   │   │   ├── rating.rs
│   │   │   └── recommendation.rs
│   │   ├── value_objects/
│   │   │   ├── mod.rs
│   │   │   ├── user_preferences.rs
│   │   │   ├── food_category.rs
│   │   │   └── nutrition_info.rs
│   │   └── repositories/
│   │       ├── mod.rs
│   │       ├── user_repository.rs
│   │       ├── food_repository.rs
│   │       ├── rating_repository.rs
│   │       └── recommendation_repository.rs
│   ├── application/
│   │   ├── mod.rs
│   │   ├── services/
│   │   │   ├── mod.rs
│   │   │   ├── user_service.rs
│   │   │   ├── food_service.rs
│   │   │   ├── rating_service.rs
│   │   │   └── recommendation_service.rs
│   │   └── use_cases/
│   │       ├── mod.rs
│   │       ├── get_recommendations.rs
│   │       ├── rate_food.rs
│   │       └── update_preferences.rs
│   ├── infrastructure/
│   │   ├── mod.rs
│   │   ├── database/
│   │   │   ├── mod.rs
│   │   │   ├── connection.rs
│   │   │   └── repositories_impl/
│   │   │       ├── mod.rs
│   │   │       ├── postgres_user_repository.rs
│   │   │       ├── postgres_food_repository.rs
│   │   │       ├── postgres_rating_repository.rs
│   │   │       └── postgres_recommendation_repository.rs
│   │   ├── cache/
│   │   │   ├── mod.rs
│   │   │   └── redis_cache.rs
│   │   └── recommendation_engine/
│   │       ├── mod.rs
│   │       ├── collaborative_filter.rs
│   │       ├── content_based.rs
│   │       └── hybrid_recommender.rs
│   ├── interfaces/
│   │   ├── mod.rs
│   │   ├── api/
│   │   │   ├── mod.rs
│   │   │   ├── handlers/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── user_handlers.rs
│   │   │   │   ├── food_handlers.rs
│   │   │   │   ├── rating_handlers.rs
│   │   │   │   └── recommendation_handlers.rs
│   │   │   ├── middleware/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── auth.rs
│   │   │   │   ├── logging.rs
│   │   │   │   └── error_handling.rs
│   │   │   ├── routes/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── user_routes.rs
│   │   │   │   ├── food_routes.rs
│   │   │   │   ├── rating_routes.rs
│   │   │   │   └── recommendation_routes.rs
│   │   │   └── server.rs
│   │   └── cli/
│   │       ├── mod.rs
│   │       └── commands.rs
│   ├── utils/
│   │   ├── mod.rs
│   │   ├── error.rs
│   │   ├── validation.rs
│   │   └── logging.rs
│   └── tests/
│       ├── integration/
│       └── unit/
└── frontend/
    ├── (可选的Web前端代码)
    └── package.json
```

## 4. 数据模型设计

### 4.1 数据库表结构

#### Users 表
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
```

#### UserPreferences 表
```sql
CREATE TABLE user_preferences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    dietary_restrictions TEXT[], -- 素食、无麸质等
    preferred_cuisines TEXT[], -- 中餐、意大利菜等
    spice_level INTEGER DEFAULT 3, -- 1-5级
    calorie_target INTEGER,
    budget_range INTEGER, -- 1-5级
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
```

#### Foods 表
```sql
CREATE TABLE foods (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    cuisine VARCHAR(50),
    category VARCHAR(50), -- 主菜、开胃菜、甜点等
    spice_level INTEGER DEFAULT 3,
    price_level INTEGER DEFAULT 3, -- 1-5级
    calories INTEGER,
    preparation_time INTEGER, -- 分钟
    dietary_tags TEXT[], -- 素食、低糖等
    ingredients TEXT[],
    image_url VARCHAR(255),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
```

#### Ratings 表
```sql
CREATE TABLE ratings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    food_id UUID REFERENCES foods(id) ON DELETE CASCADE,
    rating INTEGER NOT NULL CHECK (rating >= 1 AND rating <= 5),
    review TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id, food_id)
);
```

#### Recommendations 表
```sql
CREATE TABLE recommendations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    food_id UUID REFERENCES foods(id) ON DELETE CASCADE,
    score DECIMAL(3,2) NOT NULL,
    algorithm_type VARCHAR(50), -- collaborative, content_based, hybrid
    context JSONB, -- 推荐上下文信息
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    is_viewed BOOLEAN DEFAULT FALSE,
    is_interacted BOOLEAN DEFAULT FALSE
);
```

### 4.2 Redis缓存策略
- **热门食物缓存**: `popular_foods:{time_period}` (TTL: 1小时)
- **用户推荐缓存**: `user_recommendations:{user_id}` (TTL: 30分钟)
- **食物详情缓存**: `food:{food_id}` (TTL: 2小时)
- **用户偏好缓存**: `user_preferences:{user_id}` (TTL: 10分钟)

## 5. API接口设计

### 5.1 RESTful API端点

#### 用户管理
```
POST   /api/v1/users/register          # 用户注册
POST   /api/v1/users/login             # 用户登录
GET    /api/v1/users/profile           # 获取用户信息
PUT    /api/v1/users/profile           # 更新用户信息
GET    /api/v1/users/preferences       # 获取用户偏好
PUT    /api/v1/users/preferences       # 更新用户偏好
```

#### 食物管理
```
GET    /api/v1/foods                   # 获取食物列表
GET    /api/v1/foods/{id}              # 获取食物详情
GET    /api/v1/foods/search            # 搜索食物
GET    /api/v1/foods/popular           # 获取热门食物
POST   /api/v1/foods                   # 添加食物 (管理员)
PUT    /api/v1/foods/{id}              # 更新食物信息 (管理员)
DELETE /api/v1/foods/{id}              # 删除食物 (管理员)
```

#### 评价管理
```
POST   /api/v1/ratings                 # 提交评价
GET    /api/v1/ratings/user/{user_id}  # 获取用户评价
PUT    /api/v1/ratings/{id}            # 更新评价
DELETE /api/v1/ratings/{id}            # 删除评价
```

#### 推荐系统
```
GET    /api/v1/recommendations         # 获取个性化推荐
GET    /api/v1/recommendations/food/{food_id}  # 获取相似食物推荐
POST   /api/v1/recommendations/feedback        # 推荐反馈
GET    /api/v1/recommendations/history         # 推荐历史
```

### 5.2 请求/响应示例

#### 获取推荐
```
GET /api/v1/recommendations?limit=10&context=lunch

Response:
{
  "recommendations": [
    {
      "food": {
        "id": "uuid",
        "name": "宫保鸡丁",
        "description": "经典川菜",
        "cuisine": "川菜",
        "category": "主菜",
        "spice_level": 4,
        "price_level": 3,
        "calories": 280,
        "image_url": "https://example.com/image.jpg"
      },
      "score": 0.95,
      "reason": "符合您对川菜的偏好",
      "algorithm_type": "hybrid"
    }
  ],
  "pagination": {
    "page": 1,
    "limit": 10,
    "total": 25
  }
}
```

## 6. 推荐算法设计

### 6.1 协同过滤算法
- **用户相似度计算**: 使用余弦相似度或皮尔逊相关系数
- **物品相似度计算**: 基于用户评价历史
- **推荐生成**: 基于相似用户的偏好

### 6.2 基于内容的推荐
- **特征提取**: 食物类别、菜系、辣度、价格等
- **用户画像**: 基于历史评价和偏好设置
- **相似度匹配**: 计算食物特征与用户画像的匹配度

### 6.3 混合推荐算法
```rust
pub struct HybridRecommender {
    collaborative_weight: f64,
    content_weight: f64,
    popularity_weight: f64,
}

impl HybridRecommender {
    pub fn recommend(&self, user: &User, context: &RecommendationContext) -> Vec<Recommendation> {
        let collaborative_scores = self.collaborative_filter.recommend(user, context);
        let content_scores = self.content_based.recommend(user, context);
        let popularity_scores = self.popularity_based.recommend(context);

        // 加权融合三种算法的得分
        self.combine_scores(collaborative_scores, content_scores, popularity_scores)
    }
}
```

### 6.4 推荐上下文
- **时间**: 早餐、午餐、晚餐、夜宵
- **天气**: 热天、冷天、雨天
- **地点**: 家、办公室、外出
- **社交**: 独自用餐、聚会、约会

## 7. 部署和运维

### 7.1 Docker配置
```yaml
# docker-compose.yml
version: '3.8'
services:
  app:
    build: .
    ports:
      - "3000:3000"
    depends_on:
      - postgres
      - redis
    environment:
      DATABASE_URL: postgres://user:password@postgres/dbname
      REDIS_URL: redis://redis:6379

  postgres:
    image: postgres:14
    environment:
      POSTGRES_DB: food_recommendations
      POSTGRES_USER: user
      POSTGRES_PASSWORD: password
    volumes:
      - postgres_data:/var/lib/postgresql/data

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"
```

### 7.2 环境配置
```toml
# Cargo.toml dependencies
[dependencies]
axum = "0.7"
tokio = { version = "1.0", features = ["full"] }
sqlx = { version = "0.7", features = ["postgres", "uuid", "chrono", "json"] }
serde = { version = "1.0", features = ["derive"] }
uuid = { version = "1.0", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
redis = { version = "0.24", features = ["tokio-comp"] }
tracing = "0.1"
tracing-subscriber = "0.3"
config = "0.14"
```

## 8. 性能优化策略

### 8.1 数据库优化
- 合理的索引设计
- 查询优化和连接池
- 读写分离

### 8.2 缓存策略
- Redis多级缓存
- 预计算热门推荐
- 用户偏好缓存

### 8.3 异步处理
- 推荐计算异步化
- 批量处理和队列
- 定时任务更新模型

## 9. 安全考虑

### 9.1 认证和授权
- JWT token认证
- RBAC权限控制
- API限流

### 9.2 数据安全
- 密码加密存储
- SQL注入防护
- HTTPS传输

## 10. 测试策略

### 10.1 单元测试
- Repository层测试
- Service层测试
- 推荐算法测试

### 10.2 集成测试
- API端点测试
- 数据库集成测试
- 缓存功能测试

## 11. 项目里程碑

### Phase 1: 基础架构 (2-3周)
- 项目初始化和基础架构搭建
- 数据库设计和迁移
- 基础API框架

### Phase 2: 核心功能 (3-4周)
- 用户管理系统
- 食物管理功能
- 基础推荐算法

### Phase 3: 高级功能 (2-3周)
- 混合推荐算法
- 缓存系统
- 性能优化

### Phase 4: 部署和监控 (1-2周)
- 容器化部署
- 监控和日志
- 文档完善

## 12. 技术风险和挑战

### 12.1 推荐算法效果
- **冷启动问题**: 新用户缺乏历史数据
  - 解决方案: 基于用户注册信息和热门食物推荐
- **数据稀疏性**: 用户评价数据不足
  - 解决方案: 结合内容过滤和协同过滤

### 12.2 性能挑战
- **实时推荐延迟**: 复杂算法计算耗时
  - 解决方案: 预计算和缓存策略
- **数据库性能**: 大量推荐查询
  - 解决方案: 读写分离和索引优化

### 12.3 可扩展性
- **算法扩展**: 支持新的推荐策略
- **功能扩展**: 社交功能、AI助手等

## 总结

这份设计说明书为基于Rust的食物推荐App提供了完整的技术方案，包括：

1. **清晰的架构设计**: 采用领域驱动设计(DDD)和清洁架构
2. **合理的技术选型**: 利用Rust的性能和安全优势
3. **完整的API设计**: RESTful风格的接口规范
4. **智能推荐算法**: 混合推荐策略提升推荐质量
5. **可扩展的项目结构**: 便于后续功能迭代和维护

项目按照4个阶段实施，预计总开发时间8-12周，可以根据团队规模和具体需求调整时间安排。