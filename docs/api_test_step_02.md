# 第二阶段API测试步骤详解

## 测试环境准备

### 1. 数据库环境验证
```bash
# 检查PostgreSQL服务状态
sudo systemctl status postgresql

# 检查数据库是否监听
sudo pg_isready

# 设置postgres用户密码
sudo -u postgres psql -c "ALTER USER postgres PASSWORD 'password';"

# 验证数据库连接
PGPASSWORD=password psql -U postgres -h localhost -d foodapp_db -c "SELECT 1;"

# 检查数据库表结构
PGPASSWORD=password psql -U postgres -h localhost -d foodapp_db -c "\dt"
```

### 2. 编译和启动服务器
```bash
# 编译项目
cargo build --release

# 启动服务器（默认3000端口）
./target/release/server
```

**预期结果**: 服务器在端口3000启动，显示 "Server listening on 127.0.0.1:3000"

### 3. 验证服务器状态
```bash
# 检查端口监听状态
netstat -tlnp | grep 3000

# 预期输出: tcp 127.0.0.1:3000 LISTEN [server_process_id]
```

**如果端口冲突，可以修改端口**:
```bash
# 设置其他端口（如3001）
export PORT=3001
./target/release/server

# 然后相应更新所有curl命令中的端口号
```

## API端点测试步骤

### 测试1: 健康检查端点
```bash
# 基础健康检查
curl --noproxy "*" -s http://127.0.0.1:3000/health

# 预期输出:
# {"status":"healthy","timestamp":"2025-11-02T11:55:45.742268040+00:00","version":"0.1.0"}
```

### 测试2: 获取所有食物列表
```bash
# 获取所有食物
curl --noproxy "*" -s http://127.0.0.1:3000/api/v1/foods

# 预期结果:
# - 返回包含10个预装食物的JSON数组
# - 包含foods、total、limit、offset字段
# - total应该为10
# - 每个食物包含完整的属性信息
```

### 测试3: 获取热门食物
```bash
# 获取热门食物
curl --noproxy "*" -s http://127.0.0.1:3000/api/v1/foods/popular

# 预期结果:
# - 返回按评分排序的食物列表
# - 应该包含评分较高的食物在前
```

### 测试4: 根据ID获取单个食物
```bash
# 使用第一个食物的ID进行测试
curl --noproxy "*" -s "http://127.0.0.1:3000/api/v1/foods/7e082af7-d619-43fd-bbdb-b0257a73a4c5"

# 预期结果:
# - 返回宫保鸡丁的详细信息
# - 包含name: "宫保鸡丁"
# - 包含所有食物属性
```

### 测试5: 创建新食物
```bash
# 创建测试食物
curl --noproxy "*" -X POST -H "Content-Type: application/json" -d '{
  "name": "测试食物",
  "description": "这是一个测试食物",
  "cuisine": "测试菜系",
  "category": "测试分类",
  "spice_level": 2,
  "price_level": 3,
  "calories": 200,
  "preparation_time": 30,
  "dietary_tags": ["无麸质", "低脂"],
  "ingredients": ["测试材料1", "测试材料2"],
  "image_url": "http://example.com/image.jpg"
}' http://127.0.0.1:3000/api/v1/foods

# 预期结果:
# - 返回新创建的食物信息
# - 包含自动生成的UUID
# - 包含created_at和updated_at时间戳
# - 保存返回的ID用于下一步验证
```

### 测试6: 验证新创建的食物
```bash
# 使用上一步返回的ID（替换为实际ID）
curl --noproxy "*" -s "http://127.0.0.1:3000/api/v1/foods/YOUR_NEW_FOOD_ID"

# 预期结果:
# - 返回刚才创建的测试食物信息
# - 所有字段应该与创建时一致
```

### 测试7: 错误处理测试
```bash
# 测试不存在的食物ID
curl --noproxy "*" -s "http://127.0.0.1:3000/api/v1/foods/00000000-0000-0000-0000-000000000000"

# 预期结果:
# - 返回404状态码或相应错误信息
```

## 数据库验证步骤

### 验证1: 检查数据完整性
```bash
# 连接数据库查看食物数据
PGPASSWORD=password psql -U postgres -h localhost -d foodapp_db -c "
SELECT id, name, cuisine, category FROM foods ORDER BY created_at DESC LIMIT 5;
"

# 预期结果:
# - 看到刚创建的测试食物在列表顶部
# - 数据格式正确
```

### 验证2: 检查食物数量
```bash
# 统计食物总数
PGPASSWORD=password psql -U postgres -h localhost -d foodapp_db -c "SELECT COUNT(*) FROM foods;"

# 预期结果:
# - 应该显示11（10个预装 + 1个新创建）
```

## 故障排除指南

### 常见问题1: 服务器启动失败
```bash
# 检查端口占用
netstat -tlnp | grep 3000

# 如果端口被占用，使用其他端口
export PORT=3001
./target/release/server

# 然后相应更新所有curl命令中的端口号
```

### 常见问题2: 数据库连接失败
```bash
# 检查数据库URL配置
cat .env | grep DATABASE_URL

# 重置postgres密码
sudo -u postgres psql -c "ALTER USER postgres PASSWORD 'password';"

# 检查数据库是否存在
PGPASSWORD=password psql -U postgres -h localhost -l
```

### 常见问题3: 代理设置问题
```bash
# 如果遇到代理问题，在所有curl命令中添加 --noproxy "*"
# 或者临时禁用代理
unset http_proxy
unset https_proxy
```

### 常见问题4: 编译错误
```bash
# 清理并重新编译
cargo clean
cargo build --release

# 检查依赖
cargo check
```

## 预期测试结果检查清单

- [ ] 服务器成功启动在指定端口
- [ ] 健康检查端点返回正确状态
- [ ] 获取所有食物返回10个预装项目
- [ ] 热门食物按评分排序
- [ ] 根据ID能正确获取单个食物
- [ ] 创建新食物成功并返回ID
- [ ] 新创建的食物能被正确查询
- [ ] 不存在的ID返回适当错误
- [ ] 数据库中数据完整且正确
- [ ] API响应格式符合JSON规范

## 性能基准测试

### 响应时间测试
```bash
# 测试API响应时间
time curl --noproxy "*" -s http://127.0.0.1:3000/api/v1/foods > /dev/null

# 预期: 响应时间 < 100ms
```

### 并发测试（可选）
```bash
# 简单并发测试（如果有Apache Bench）
# ab -n 100 -c 10 http://127.0.0.1:3000/api/v1/foods
```

## 测试数据参考

### 预装食物数据示例
```json
{
  "id": "7e082af7-d619-43fd-bbdb-b0257a73a4c5",
  "name": "宫保鸡丁",
  "description": "经典川菜，鸡肉配花生，口感麻辣鲜香",
  "cuisine": "川菜",
  "category": "主菜",
  "spice_level": 4,
  "price_level": 3,
  "calories": 280,
  "preparation_time": 25,
  "dietary_tags": ["无麸质"],
  "ingredients": ["鸡肉", "花生", "干辣椒", "花椒", "葱姜蒜"]
}
```

### 创建食物请求格式
```json
{
  "name": "食物名称",
  "description": "食物描述",
  "cuisine": "菜系",
  "category": "分类",
  "spice_level": 1-5,
  "price_level": 1-5,
  "calories": 数字,
  "preparation_time": 分钟数,
  "dietary_tags": ["标签1", "标签2"],
  "ingredients": ["材料1", "材料2"],
  "image_url": "图片URL（可选）"
}
```

---

**注意**: 在执行测试时，请按照顺序进行，确保每个步骤都成功后再进行下一步。如果遇到问题，请参考故障排除指南。