-- Draft 10.1: Platform-Aware Architecture (TiDB Global Memory)
-- Separating Platform Infrastructure from User Work Products.

-- ==========================================
-- I. USER LAYER (สิ่งที่ผู้ใช้เป็นเจ้าของ)
-- ==========================================

-- 1. Identity & Access
CREATE TABLE users (
    id VARCHAR(36) PRIMARY KEY,
    openId VARCHAR(64) NOT NULL UNIQUE,
    name TEXT,
    email VARCHAR(320),
    role ENUM('user', 'admin') DEFAULT 'user' NOT NULL,
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updatedAt DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP NOT NULL,
    deletedAt DATETIME NULL
);

CREATE TABLE user_accounts (
    id VARCHAR(36) PRIMARY KEY,
    userId VARCHAR(36) NOT NULL,
    apiKey VARCHAR(255) NOT NULL UNIQUE,
    tier ENUM('free', 'pro', 'enterprise') DEFAULT 'free' NOT NULL,
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (userId) REFERENCES users(id)
);

-- 2. Workspaces
CREATE TABLE workspaces (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    ownerId VARCHAR(36) NOT NULL,
    settings JSON,
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updatedAt DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP NOT NULL,
    deletedAt DATETIME NULL,
    FOREIGN KEY (ownerId) REFERENCES users(id)
);

-- 3. User Agents (บอทที่ผู้ใช้สร้าง/ปรับแต่งเอง)
CREATE TABLE agents (
    id VARCHAR(36) PRIMARY KEY,
    workspaceId VARCHAR(36) NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    systemPrompt TEXT NOT NULL,
    model VARCHAR(255) DEFAULT 'gpt-4' NOT NULL,
    temperature INT DEFAULT 70 NOT NULL,
    capabilities JSON,
    createdBy VARCHAR(36) NOT NULL,
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updatedAt DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP NOT NULL,
    deletedAt DATETIME NULL,
    FOREIGN KEY (workspaceId) REFERENCES workspaces(id),
    FOREIGN KEY (createdBy) REFERENCES users(id)
);

-- 4. Work Results (ประวัติและผลลัพธ์ของงาน)
CREATE TABLE workflow_executions (
    id VARCHAR(36) PRIMARY KEY,
    workspaceId VARCHAR(36) NOT NULL,
    workflowName VARCHAR(255) NOT NULL,
    triggeredBy VARCHAR(36) NOT NULL,
    prompt TEXT NOT NULL,
    status ENUM('pending', 'success', 'failed') DEFAULT 'pending' NOT NULL,
    result TEXT,
    error TEXT,
    completedAt DATETIME,
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    metadata JSON,
    FOREIGN KEY (workspaceId) REFERENCES workspaces(id),
    FOREIGN KEY (triggeredBy) REFERENCES users(id)
);

-- 5. Chat History
CREATE TABLE conversations (
    id VARCHAR(36) PRIMARY KEY,
    workspaceId VARCHAR(36) NOT NULL,
    agentId VARCHAR(36) NOT NULL,
    userId VARCHAR(36) NOT NULL,
    title VARCHAR(255),
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updatedAt DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (workspaceId) REFERENCES workspaces(id),
    FOREIGN KEY (agentId) REFERENCES agents(id),
    FOREIGN KEY (userId) REFERENCES users(id)
);

CREATE TABLE messages (
    id VARCHAR(36) PRIMARY KEY,
    conversationId VARCHAR(36) NOT NULL,
    role ENUM('user', 'assistant', 'system') NOT NULL,
    content TEXT NOT NULL,
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (conversationId) REFERENCES conversations(id)
);

-- ==========================================
-- II. PLATFORM LAYER (ระบบเบื้องหลังของเรา)
-- ==========================================

-- 6. Platform Workers (นักจัดการเบื้องหลัง: Curator, Dream, CodeAgent)
CREATE TABLE platform_workers (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    type ENUM('curator', 'dream', 'orchestrator', 'worker') NOT NULL,
    status ENUM('idle', 'busy', 'offline') DEFAULT 'offline' NOT NULL,
    capabilities JSON, -- รันอะไรได้บ้าง
    endpoint VARCHAR(255), -- gRPC/HTTP address
    lastHeartbeat DATETIME,
    version VARCHAR(50),
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- 7. Sandbox Resource Management
CREATE TABLE sandbox_instances (
    id VARCHAR(36) PRIMARY KEY,
    workspaceId VARCHAR(36) NOT NULL,
    workerId VARCHAR(36), -- พนักงานคนไหนคุมอยู่
    status ENUM('active', 'suspended', 'terminated') DEFAULT 'active' NOT NULL,
    resourceLimits JSON, -- CPU, Memory
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    expiresAt DATETIME,
    FOREIGN KEY (workspaceId) REFERENCES workspaces(id),
    FOREIGN KEY (workerId) REFERENCES platform_workers(id)
);

-- 8. Governance & Auditing
CREATE TABLE audit_logs (
    id VARCHAR(36) PRIMARY KEY,
    workspaceId VARCHAR(36) NOT NULL,
    userId VARCHAR(36),
    action VARCHAR(255) NOT NULL,
    resource VARCHAR(255) NOT NULL,
    resourceId VARCHAR(36),
    createdAt DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL
);
