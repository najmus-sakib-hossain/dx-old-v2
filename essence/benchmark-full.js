/**
 * DX Serializer Full Token Efficiency Benchmark
 * 
 * Tests DX Serializer (.dsr) against the same real-world datasets that TOON uses:
 * - Uniform employee records (100 records)
 * - E-commerce orders with nested structures (50 orders)
 * - Time-series analytics data (60 days)
 * - Top 100 GitHub repositories
 * - Semi-uniform event logs (75 logs)
 * - Deeply nested configuration
 * 
 * Usage: node benchmark-full.js
 */

const fs = require('fs');
const path = require('path');

// Seed for reproducibility (same as TOON)
let seed = 12345;
function seededRandom() {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    return seed / 0x7fffffff;
}

function randomInt(min, max) {
    return Math.floor(seededRandom() * (max - min + 1)) + min;
}

function randomFloat(min, max, decimals = 2) {
    const val = seededRandom() * (max - min) + min;
    return Number(val.toFixed(decimals));
}

function randomBool(probability = 0.5) {
    return seededRandom() < probability;
}

function randomChoice(arr) {
    return arr[Math.floor(seededRandom() * arr.length)];
}

// Character-per-token ratio (using cl100k_base approximation like TOON)
const CHARS_PER_TOKEN = 4.0;

function countTokens(content) {
    return Math.max(1, Math.ceil(content.length / CHARS_PER_TOKEN));
}

function createBar(value, maxValue, width = 20) {
    const filled = Math.round((value / maxValue) * width);
    return '█'.repeat(filled) + '░'.repeat(width - filled);
}

// ============================================================================
// DATA GENERATORS (matching TOON's datasets.ts)
// ============================================================================

const DEPARTMENTS = ['Engineering', 'Sales', 'Marketing', 'HR', 'Operations', 'Finance'];
const FIRST_NAMES = ['James', 'Mary', 'John', 'Patricia', 'Robert', 'Jennifer', 'Michael', 'Linda', 'William', 'Elizabeth', 'David', 'Barbara', 'Richard', 'Susan', 'Joseph', 'Jessica', 'Thomas', 'Sarah', 'Charles', 'Karen'];
const LAST_NAMES = ['Smith', 'Johnson', 'Williams', 'Brown', 'Jones', 'Garcia', 'Miller', 'Davis', 'Rodriguez', 'Martinez', 'Hernandez', 'Lopez', 'Gonzalez', 'Wilson', 'Anderson', 'Thomas', 'Taylor', 'Moore', 'Jackson', 'Martin'];
const PRODUCT_NAMES = ['Wireless Mouse', 'USB Cable', 'Laptop Stand', 'Keyboard', 'Webcam', 'Headphones', 'Monitor', 'Desk Lamp'];
const ORDER_STATUSES = ['pending', 'processing', 'shipped', 'delivered', 'cancelled'];
const ENDPOINTS = ['/api/users', '/api/orders', '/api/products', '/api/auth', '/api/payments'];
const LOG_LEVELS = ['info', 'warn', 'error'];
const ERROR_MESSAGES = ['Database connection timeout', 'Invalid authentication token', 'Resource not found', 'Internal server error', 'Rate limit exceeded'];

function generateName() {
    return `${randomChoice(FIRST_NAMES)} ${randomChoice(LAST_NAMES)}`;
}

function generateEmail(name) {
    const [first, last] = name.toLowerCase().split(' ');
    return `${first}.${last}@example.com`;
}

function generatePhone() {
    return `+1-${randomInt(200, 999)}-${randomInt(100, 999)}-${randomInt(1000, 9999)}`;
}

// Generate employee data (uniform tabular structure)
function generateEmployees(count) {
    return Array.from({ length: count }, (_, i) => ({
        id: i + 1,
        name: generateName(),
        email: generateEmail(generateName()),
        department: DEPARTMENTS[i % DEPARTMENTS.length],
        salary: randomInt(45000, 150000),
        yearsExperience: randomInt(1, 25),
        active: randomBool(0.8),
    }));
}

// Generate e-commerce orders (nested structure)
function generateOrders(count) {
    return Array.from({ length: count }, (_, i) => {
        const customerName = generateName();
        const itemCount = randomInt(1, 4);
        const items = Array.from({ length: itemCount }, (_, j) => ({
            sku: `SKU-${String(randomInt(100000, 999999)).toUpperCase()}`,
            name: PRODUCT_NAMES[j % PRODUCT_NAMES.length],
            quantity: randomInt(1, 5),
            price: randomFloat(9.99, 199.99),
        }));
        const subtotal = Number(items.reduce((sum, item) => sum + item.price * item.quantity, 0).toFixed(2));
        const tax = Number((subtotal * 0.08).toFixed(2));
        const total = Number((subtotal + tax).toFixed(2));

        return {
            orderId: `ORD-${String(i + 1).padStart(4, '0')}`,
            customer: {
                id: (i % 20) + 1,
                name: customerName,
                email: generateEmail(customerName),
                phone: generatePhone(),
            },
            items,
            subtotal,
            tax,
            total,
            status: ORDER_STATUSES[i % ORDER_STATUSES.length],
            orderDate: `2025-${String(randomInt(1, 12)).padStart(2, '0')}-${String(randomInt(1, 28)).padStart(2, '0')}`,
        };
    });
}

// Generate analytics time-series data
function generateAnalyticsData(days) {
    const startDate = new Date('2025-01-01');
    return Array.from({ length: days }, (_, i) => {
        const currentDate = new Date(startDate);
        currentDate.setDate(currentDate.getDate() + i);
        const isWeekend = currentDate.getDay() === 0 || currentDate.getDay() === 6;
        const weekendMultiplier = isWeekend ? 0.7 : 1.0;
        const views = Math.round(5000 * weekendMultiplier + randomInt(-1000, 3000));
        const clicks = Math.round(views * randomFloat(0.02, 0.08));
        const conversions = Math.round(clicks * randomFloat(0.05, 0.15));
        const revenue = Number((conversions * randomFloat(49.99, 299.99)).toFixed(2));

        return {
            date: currentDate.toISOString().split('T')[0],
            views,
            clicks,
            conversions,
            revenue,
            bounceRate: randomFloat(0.3, 0.7),
        };
    });
}

// Generate event logs (semi-uniform structure)
function generateEventLogs(count) {
    return Array.from({ length: count }, () => {
        const level = randomChoice(LOG_LEVELS);
        const hasError = level === 'error' || (level === 'warn' && randomBool(0.3));
        const log = {
            timestamp: `2025-01-${String(randomInt(1, 28)).padStart(2, '0')}T${String(randomInt(0, 23)).padStart(2, '0')}:${String(randomInt(0, 59)).padStart(2, '0')}:${String(randomInt(0, 59)).padStart(2, '0')}Z`,
            level,
            endpoint: randomChoice(ENDPOINTS),
            statusCode: hasError ? randomInt(400, 599) : randomInt(200, 299),
            responseTime: randomInt(10, 5000),
            userId: randomInt(1000, 9999),
        };
        if (hasError) {
            log.error = {
                message: randomChoice(ERROR_MESSAGES),
                stack: `Error: Something went wrong\n  at handler\n  at process`,
                retryable: randomBool(0.6),
            };
        }
        return log;
    });
}

// Generate deeply nested configuration
function generateNestedConfig() {
    return {
        environment: randomChoice(['production', 'staging', 'development']),
        version: `${randomInt(1, 5)}.${randomInt(0, 9)}.${randomInt(0, 20)}`,
        database: {
            host: 'db.example.com',
            port: 5432,
            name: 'myapp_db',
            pool: { min: 2, max: randomInt(10, 50), idleTimeout: 30000 },
            replicas: [
                { host: 'replica-1.example.com', port: 5432, priority: 1 },
                { host: 'replica-2.example.com', port: 5432, priority: 2 },
                { host: 'replica-3.example.com', port: 5432, priority: 3 },
            ],
        },
        features: {
            darkMode: {
                enabled: randomBool(),
                rollout: randomInt(0, 100),
                variants: [
                    { name: 'default', weight: 70, config: { theme: 'dark', animations: true } },
                    { name: 'minimal', weight: 30, config: { theme: 'dark', animations: false } },
                ],
            },
            analytics: {
                enabled: randomBool(),
                rollout: randomInt(0, 100),
                variants: [{ name: 'full', weight: 100, config: { tracking: 'all', sampling: 1.0 } }],
            },
        },
        authentication: {
            providers: [
                { name: 'oauth2', clientId: 'abc-123-def', scopes: ['read', 'write', 'admin'], config: { authUrl: 'https://auth.example.com', tokenUrl: 'https://token.example.com' } },
                { name: 'saml', clientId: 'xyz-789-uvw', scopes: ['read'], config: { entryPoint: 'https://saml.example.com', cert: 'MIIC...' } },
            ],
            session: { secret: 'super-secret-key-12345', duration: 86400, refreshThreshold: 3600 },
        },
        permissions: {
            roles: {
                admin: { permissions: ['read', 'write', 'delete', 'manage_users', 'manage_roles'], inherits: [] },
                editor: { permissions: ['read', 'write'], inherits: ['viewer'] },
                viewer: { permissions: ['read'], inherits: [] },
            },
            groups: {
                engineering: { members: ['alice@example.com', 'bob@example.com', 'charlie@example.com'], roles: ['admin', 'editor'] },
                support: { members: ['dave@example.com', 'eve@example.com'], roles: ['viewer'] },
            },
        },
    };
}

// Load GitHub repos from TOON's data file
function loadGitHubRepos() {
    const reposPath = path.join(__dirname, '..', 'integrations', 'toon', 'benchmarks', 'data', 'github-repos.json');
    return JSON.parse(fs.readFileSync(reposPath, 'utf-8'));
}


// ============================================================================
// FORMAT SERIALIZERS
// ============================================================================

// JSON pretty format
function toJsonPretty(data) {
    return JSON.stringify(data, null, 2);
}

// JSON compact format
function toJsonCompact(data) {
    return JSON.stringify(data);
}

// YAML format (simplified)
function toYaml(data, indent = 0) {
    const spaces = '  '.repeat(indent);
    if (data === null || data === undefined) return 'null';
    if (typeof data === 'boolean') return data ? 'true' : 'false';
    if (typeof data === 'number') return String(data);
    if (typeof data === 'string') {
        if (data.includes('\n') || data.includes(':') || data.includes('#') || data.includes('"') || data.includes("'")) {
            return `"${data.replace(/"/g, '\\"')}"`;
        }
        return data;
    }
    if (Array.isArray(data)) {
        if (data.length === 0) return '[]';
        return data.map(item => {
            if (typeof item === 'object' && item !== null) {
                const inner = toYaml(item, indent + 1).trim();
                return `${spaces}- ${inner.replace(/\n/g, '\n' + spaces + '  ')}`;
            }
            return `${spaces}- ${toYaml(item, indent + 1)}`;
        }).join('\n');
    }
    if (typeof data === 'object') {
        const entries = Object.entries(data);
        if (entries.length === 0) return '{}';
        return entries.map(([key, value]) => {
            if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
                return `${spaces}${key}:\n${toYaml(value, indent + 1)}`;
            }
            if (Array.isArray(value)) {
                return `${spaces}${key}:\n${toYaml(value, indent + 1)}`;
            }
            return `${spaces}${key}: ${toYaml(value, indent)}`;
        }).join('\n');
    }
    return String(data);
}

// XML format (simplified)
function toXml(data, rootName = 'root', indent = 0) {
    const spaces = '  '.repeat(indent);
    if (data === null || data === undefined) return `${spaces}<${rootName}/>`;
    if (typeof data !== 'object') {
        return `${spaces}<${rootName}>${escapeXml(String(data))}</${rootName}>`;
    }
    if (Array.isArray(data)) {
        return data.map((item, i) => toXml(item, 'item', indent)).join('\n');
    }
    const inner = Object.entries(data).map(([key, value]) => {
        if (Array.isArray(value)) {
            const items = value.map(item => toXml(item, singularize(key), indent + 1)).join('\n');
            return `${spaces}  <${key}>\n${items}\n${spaces}  </${key}>`;
        }
        return toXml(value, key, indent + 1);
    }).join('\n');
    return `${spaces}<${rootName}>\n${inner}\n${spaces}</${rootName}>`;
}

function escapeXml(str) {
    return str.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function singularize(word) {
    if (word.endsWith('ies')) return word.slice(0, -3) + 'y';
    if (word.endsWith('s')) return word.slice(0, -1);
    return word;
}

// CSV format (for flat tabular data only)
function toCsv(data, arrayKey) {
    const arr = data[arrayKey];
    if (!arr || !Array.isArray(arr) || arr.length === 0) return '';
    const headers = Object.keys(arr[0]);
    const rows = arr.map(item => headers.map(h => {
        const val = item[h];
        if (typeof val === 'string' && (val.includes(',') || val.includes('"') || val.includes('\n'))) {
            return `"${val.replace(/"/g, '""')}"`;
        }
        return val;
    }).join(','));
    return [headers.join(','), ...rows].join('\n');
}

// TOON format (YAML-like with tabular arrays)
function toToon(data, indent = 0) {
    const spaces = '  '.repeat(indent);
    if (data === null || data === undefined) return '';
    if (typeof data === 'boolean') return data ? 'true' : 'false';
    if (typeof data === 'number') return String(data);
    if (typeof data === 'string') {
        if (data.includes(',') || data.includes('\n')) {
            return `"${data.replace(/"/g, '\\"')}"`;
        }
        return data;
    }
    if (Array.isArray(data)) {
        if (data.length === 0) return '[]';
        // Check if all items are uniform objects (tabular)
        if (data.every(item => typeof item === 'object' && item !== null && !Array.isArray(item))) {
            const allKeys = new Set();
            data.forEach(item => Object.keys(item).forEach(k => allKeys.add(k)));
            const keys = Array.from(allKeys);
            // Check if all items have same primitive keys (tabular eligible)
            const isTabular = data.every(item =>
                keys.every(k => {
                    const v = item[k];
                    return v === undefined || v === null || typeof v !== 'object';
                })
            );
            if (isTabular) {
                const header = `[${data.length}]{${keys.join(',')}}:`;
                const rows = data.map(item =>
                    '  ' + keys.map(k => {
                        const v = item[k];
                        if (v === undefined || v === null) return '';
                        if (typeof v === 'string' && v.includes(',')) return `"${v}"`;
                        return v;
                    }).join(',')
                );
                return header + '\n' + rows.join('\n');
            }
        }
        // Non-tabular array
        return data.map(item => `${spaces}- ${toToon(item, indent)}`).join('\n');
    }
    if (typeof data === 'object') {
        return Object.entries(data).map(([key, value]) => {
            if (Array.isArray(value) && value.length > 0 && typeof value[0] === 'object') {
                // Check for tabular
                const allKeys = new Set();
                value.forEach(item => Object.keys(item).forEach(k => allKeys.add(k)));
                const keys = Array.from(allKeys);
                const isTabular = value.every(item =>
                    keys.every(k => {
                        const v = item[k];
                        return v === undefined || v === null || typeof v !== 'object';
                    })
                );
                if (isTabular) {
                    const header = `${spaces}${key}[${value.length}]{${keys.join(',')}}:`;
                    const rows = value.map(item =>
                        spaces + '  ' + keys.map(k => {
                            const v = item[k];
                            if (v === undefined || v === null) return '';
                            if (typeof v === 'string' && v.includes(',')) return `"${v}"`;
                            return v;
                        }).join(',')
                    );
                    return header + '\n' + rows.join('\n');
                }
            }
            if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
                return `${spaces}${key}:\n${toToon(value, indent + 1)}`;
            }
            if (Array.isArray(value)) {
                if (value.every(v => typeof v !== 'object')) {
                    return `${spaces}${key}[${value.length}]: ${value.join(',')}`;
                }
                return `${spaces}${key}:\n${toToon(value, indent + 1)}`;
            }
            return `${spaces}${key}: ${toToon(value, indent)}`;
        }).join('\n');
    }
    return String(data);
}

// DX Serializer (.dsr) format
function toDsr(data, rootName = '') {
    if (data === null || data === undefined) return '';
    if (typeof data === 'boolean') return data ? 'true' : 'false';
    if (typeof data === 'number') return String(data);
    if (typeof data === 'string') {
        // Only quote if contains comma or newline (escape chars)
        if (data.includes(',') || data.includes('\n') || data.includes('\\')) {
            return `"${data.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, '\\n')}"`;
        }
        return data;
    }
    if (Array.isArray(data)) {
        if (data.length === 0) return '[]';
        // Check if all items are uniform objects (tabular)
        if (data.every(item => typeof item === 'object' && item !== null && !Array.isArray(item))) {
            return serializeDsrTable(data, rootName);
        }
        // Simple array
        const items = data.map(item => toDsr(item));
        // Use spaces if no item contains spaces, otherwise use commas
        const needsCommas = items.some(item => item.includes(' '));
        return needsCommas ? items.join(',') : items.join(' ');
    }
    if (typeof data === 'object') {
        return serializeDsrObject(data);
    }
    return String(data);
}

function serializeDsrObject(obj) {
    const lines = [];
    for (const [key, value] of Object.entries(obj)) {
        if (Array.isArray(value) && value.length > 0 && typeof value[0] === 'object') {
            lines.push(serializeDsrTable(value, key));
        } else if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
            // Nested object as key[k=v,k=v]
            const pairs = Object.entries(value).map(([k, v]) => {
                if (typeof v === 'object' && v !== null) {
                    return `${k}=${toDsr(v)}`;
                }
                return `${k}=${toDsr(v)}`;
            });
            lines.push(`${key}[${pairs.join(',')}]`);
        } else if (Array.isArray(value)) {
            // Simple array
            const items = value.map(v => toDsr(v));
            const needsCommas = items.some(item => item.includes(' '));
            lines.push(`${key}:${value.length}=${needsCommas ? items.join(',') : items.join(' ')}`);
        } else {
            lines.push(`${key}=${toDsr(value)}`);
        }
    }
    return lines.join('\n');
}

function serializeDsrTable(arr, name) {
    if (arr.length === 0) return `${name}[]`;

    // Get all keys and check for nested objects
    const allKeys = new Set();
    const nestedKeys = new Set();
    arr.forEach(item => {
        Object.entries(item).forEach(([k, v]) => {
            allKeys.add(k);
            if (typeof v === 'object' && v !== null) {
                nestedKeys.add(k);
            }
        });
    });
    const keys = Array.from(allKeys);

    // Build schema
    const schema = keys.map(k => {
        if (nestedKeys.has(k)) {
            // Get nested object keys from first item that has this key
            const sample = arr.find(item => item[k] && typeof item[k] === 'object');
            if (sample && sample[k]) {
                if (Array.isArray(sample[k])) {
                    // Nested array
                    if (sample[k].length > 0 && typeof sample[k][0] === 'object') {
                        const nestedObjKeys = Object.keys(sample[k][0]);
                        return `${k}(${nestedObjKeys.join(',')})[]`;
                    }
                    return `${k}[]`;
                }
                const nestedObjKeys = Object.keys(sample[k]);
                return `${k}(${nestedObjKeys.join(',')})`;
            }
        }
        return k;
    }).join(',');

    // Build rows
    const rows = arr.map(item => {
        const values = keys.map(k => {
            const v = item[k];
            if (v === undefined || v === null) return '';
            if (typeof v === 'object' && !Array.isArray(v)) {
                // Nested object as (v1,v2,...)
                const vals = Object.values(v).map(nv => toDsr(nv));
                return `(${vals.join(',')})`;
            }
            if (Array.isArray(v)) {
                // Nested array
                if (v.length === 0) return '[]';
                if (typeof v[0] === 'object') {
                    const items = v.map(item => {
                        const vals = Object.values(item).map(nv => toDsr(nv));
                        return `(${vals.join(',')})`;
                    });
                    return `[${items.join('')}]`;
                }
                return `[${v.map(x => toDsr(x)).join(',')}]`;
            }
            return toDsr(v);
        });
        return values.join(',');
    });

    return `${name}:${arr.length}(${schema})[\n${rows.join('\n')}]`;
}


// ============================================================================
// BENCHMARK DATASETS
// ============================================================================

const DATASETS = [
    {
        name: 'tabular',
        description: 'Uniform employee records',
        emoji: '👥',
        tabularEligibility: 100,
        supportsCSV: true,
        generate: () => ({ employees: generateEmployees(100) }),
        csvKey: 'employees',
    },
    {
        name: 'nested',
        description: 'E-commerce orders with nested structures',
        emoji: '🛒',
        tabularEligibility: 33,
        supportsCSV: false,
        generate: () => ({ orders: generateOrders(50) }),
    },
    {
        name: 'analytics',
        description: 'Time-series analytics data',
        emoji: '📈',
        tabularEligibility: 100,
        supportsCSV: true,
        generate: () => ({ metrics: generateAnalyticsData(60) }),
        csvKey: 'metrics',
    },
    {
        name: 'github',
        description: 'Top 100 GitHub repositories',
        emoji: '⭐',
        tabularEligibility: 100,
        supportsCSV: true,
        generate: () => ({ repositories: loadGitHubRepos() }),
        csvKey: 'repositories',
    },
    {
        name: 'event-logs',
        description: 'Semi-uniform event logs',
        emoji: '🧾',
        tabularEligibility: 50,
        supportsCSV: false,
        generate: () => ({ logs: generateEventLogs(75) }),
    },
    {
        name: 'nested-config',
        description: 'Deeply nested configuration',
        emoji: '🧩',
        tabularEligibility: 0,
        supportsCSV: false,
        generate: () => generateNestedConfig(),
    },
];

// ============================================================================
// BENCHMARK RUNNER
// ============================================================================

function runBenchmark() {
    const results = [];

    for (const dataset of DATASETS) {
        // Reset seed for reproducibility
        seed = 12345;
        const data = dataset.generate();

        const formats = {};

        // JSON pretty
        const jsonPretty = toJsonPretty(data);
        formats['json-pretty'] = { content: jsonPretty, tokens: countTokens(jsonPretty) };

        // JSON compact
        const jsonCompact = toJsonCompact(data);
        formats['json-compact'] = { content: jsonCompact, tokens: countTokens(jsonCompact) };

        // YAML
        const yaml = toYaml(data);
        formats['yaml'] = { content: yaml, tokens: countTokens(yaml) };

        // XML
        const xml = toXml(data, 'data');
        formats['xml'] = { content: xml, tokens: countTokens(xml) };

        // CSV (if supported)
        if (dataset.supportsCSV && dataset.csvKey) {
            const csv = toCsv(data, dataset.csvKey);
            formats['csv'] = { content: csv, tokens: countTokens(csv) };
        }

        // TOON
        const toon = toToon(data);
        formats['toon'] = { content: toon, tokens: countTokens(toon) };

        // DX Serializer (.dsr)
        const dsr = toDsr(data);
        formats['dsr'] = { content: dsr, tokens: countTokens(dsr) };

        results.push({
            dataset,
            formats,
        });
    }

    return results;
}

// ============================================================================
// REPORT GENERATION
// ============================================================================

const COMPARISON_ORDER = ['json-pretty', 'json-compact', 'yaml', 'xml'];
const FORMATTER_NAMES = {
    'json-pretty': 'JSON',
    'json-compact': 'JSON compact',
    'yaml': 'YAML',
    'xml': 'XML',
    'csv': 'CSV',
    'toon': 'TOON',
    'dsr': 'DX Serializer',
};

function formatComparisonLine(baseTokens, compareTokens, formatName, isLast = false) {
    const savings = compareTokens - baseTokens;
    const savingsPercent = (savings / compareTokens) * 100;
    const signedPercent = savingsPercent >= 0
        ? `−${savingsPercent.toFixed(1)}%`
        : `+${Math.abs(savingsPercent).toFixed(1)}%`;
    const connector = isLast ? '└─' : '├─';
    const tokenStr = compareTokens.toLocaleString('en-US').padStart(7);
    const label = FORMATTER_NAMES[formatName] || formatName;
    return `${connector} vs ${label.padEnd(13)} (${signedPercent.padStart(7)})              ${tokenStr} tokens`;
}

function generateDatasetChart(result, showDsr = true) {
    const { dataset, formats } = result;
    const toon = formats.toon;
    const dsr = formats.dsr;
    const jsonPretty = formats['json-pretty'];

    const emoji = dataset.emoji;
    const eligibility = dataset.tabularEligibility;
    const name = dataset.description;

    // Calculate percentages relative to JSON
    const toonPercentage = Math.min(100, (toon.tokens / jsonPretty.tokens) * 100);
    const dsrPercentage = Math.min(100, (dsr.tokens / jsonPretty.tokens) * 100);

    const lines = [];
    lines.push(`${emoji} ${name}  ┊  Tabular: ${eligibility}%`);
    lines.push(`   │`);

    if (dataset.supportsCSV && formats.csv) {
        const csv = formats.csv;
        const csvPercentage = Math.min(100, (csv.tokens / toon.tokens) * 100);
        const csvBar = createBar(csvPercentage, 100);
        lines.push(`   CSV                 ${csvBar}   ${csv.tokens.toLocaleString('en-US').padStart(7)} tokens`);
    }

    // TOON line
    const toonBar = createBar(toonPercentage, 100);
    const toonStr = toon.tokens.toLocaleString('en-US').padStart(7);
    if (dataset.supportsCSV && formats.csv) {
        const csvOverhead = ((toon.tokens - formats.csv.tokens) / formats.csv.tokens) * 100;
        lines.push(`   TOON                ${toonBar}   ${toonStr} tokens   (+${csvOverhead.toFixed(1)}% vs CSV)`);
    } else {
        lines.push(`   TOON                ${toonBar}   ${toonStr} tokens`);
    }

    // DSR line (our format!)
    if (showDsr) {
        const dsrBar = createBar(dsrPercentage, 100);
        const dsrStr = dsr.tokens.toLocaleString('en-US').padStart(7);
        const dsrVsToon = ((dsr.tokens - toon.tokens) / toon.tokens) * 100;
        const dsrVsToonStr = dsrVsToon >= 0 ? `+${dsrVsToon.toFixed(1)}%` : `${dsrVsToon.toFixed(1)}%`;
        lines.push(`   DX Serializer       ${dsrBar}   ${dsrStr} tokens   (${dsrVsToonStr} vs TOON)`);
    }

    // Comparison lines vs TOON
    for (let i = 0; i < COMPARISON_ORDER.length; i++) {
        const formatName = COMPARISON_ORDER[i];
        const format = formats[formatName];
        if (format) {
            const isLast = i === COMPARISON_ORDER.length - 1;
            lines.push(`   ${formatComparisonLine(toon.tokens, format.tokens, formatName, isLast)}`);
        }
    }

    return lines.join('\n');
}

function generateMarkdownReport(results) {
    const lines = [];

    lines.push('# DX Serializer vs TOON Token Efficiency Benchmark');
    lines.push('');
    lines.push('Comprehensive comparison using the same real-world datasets that TOON benchmarks against.');
    lines.push('');
    lines.push('> **DX Serializer Rules:**');
    lines.push('> - Use commas as separators when text contains spaces');
    lines.push('> - Use spaces as separators when no text has spaces');
    lines.push('> - Only quote strings with escape characters (`\\n`, `\\,`, etc.)');
    lines.push('');

    // Separate by CSV support
    const mixedStructure = results.filter(r => !r.dataset.supportsCSV);
    const flatOnly = results.filter(r => r.dataset.supportsCSV);

    // Mixed-Structure Track
    lines.push('## Mixed-Structure Track');
    lines.push('');
    lines.push('Datasets with nested or semi-uniform structures. CSV excluded as it cannot properly represent these structures.');
    lines.push('');
    lines.push('```');

    for (const result of mixedStructure) {
        lines.push(generateDatasetChart(result));
        lines.push('');
    }

    // Mixed totals
    const mixedToonTotal = mixedStructure.reduce((sum, r) => sum + r.formats.toon.tokens, 0);
    const mixedDsrTotal = mixedStructure.reduce((sum, r) => sum + r.formats.dsr.tokens, 0);
    const mixedJsonTotal = mixedStructure.reduce((sum, r) => sum + r.formats['json-pretty'].tokens, 0);

    lines.push('──────────────────────────────────── Total ────────────────────────────────────');
    const mixedToonBar = createBar((mixedToonTotal / mixedJsonTotal) * 100, 100);
    const mixedDsrBar = createBar((mixedDsrTotal / mixedJsonTotal) * 100, 100);
    lines.push(`   TOON                ${mixedToonBar}   ${mixedToonTotal.toLocaleString('en-US').padStart(7)} tokens`);
    const mixedDsrVsToon = ((mixedDsrTotal - mixedToonTotal) / mixedToonTotal) * 100;
    lines.push(`   DX Serializer       ${mixedDsrBar}   ${mixedDsrTotal.toLocaleString('en-US').padStart(7)} tokens   (${mixedDsrVsToon >= 0 ? '+' : ''}${mixedDsrVsToon.toFixed(1)}% vs TOON)`);

    for (let i = 0; i < COMPARISON_ORDER.length; i++) {
        const formatName = COMPARISON_ORDER[i];
        const total = mixedStructure.reduce((sum, r) => sum + r.formats[formatName].tokens, 0);
        const isLast = i === COMPARISON_ORDER.length - 1;
        lines.push(`   ${formatComparisonLine(mixedToonTotal, total, formatName, isLast)}`);
    }
    lines.push('```');
    lines.push('');

    // Flat-Only Track
    lines.push('## Flat-Only Track');
    lines.push('');
    lines.push('Datasets with flat tabular structures where CSV is applicable.');
    lines.push('');
    lines.push('```');

    for (const result of flatOnly) {
        lines.push(generateDatasetChart(result));
        lines.push('');
    }

    // Flat totals
    const flatToonTotal = flatOnly.reduce((sum, r) => sum + r.formats.toon.tokens, 0);
    const flatDsrTotal = flatOnly.reduce((sum, r) => sum + r.formats.dsr.tokens, 0);
    const flatCsvTotal = flatOnly.reduce((sum, r) => sum + (r.formats.csv?.tokens || 0), 0);
    const flatJsonTotal = flatOnly.reduce((sum, r) => sum + r.formats['json-pretty'].tokens, 0);

    lines.push('──────────────────────────────────── Total ────────────────────────────────────');
    const flatCsvBar = createBar((flatCsvTotal / flatToonTotal) * 100, 100);
    const flatToonBar = createBar(100, 100);
    const flatDsrBar = createBar((flatDsrTotal / flatToonTotal) * 100, 100);
    lines.push(`   CSV                 ${flatCsvBar}   ${flatCsvTotal.toLocaleString('en-US').padStart(7)} tokens`);
    const flatToonVsCsv = ((flatToonTotal - flatCsvTotal) / flatCsvTotal) * 100;
    lines.push(`   TOON                ${flatToonBar}   ${flatToonTotal.toLocaleString('en-US').padStart(7)} tokens   (+${flatToonVsCsv.toFixed(1)}% vs CSV)`);
    const flatDsrVsToon = ((flatDsrTotal - flatToonTotal) / flatToonTotal) * 100;
    lines.push(`   DX Serializer       ${flatDsrBar}   ${flatDsrTotal.toLocaleString('en-US').padStart(7)} tokens   (${flatDsrVsToon >= 0 ? '+' : ''}${flatDsrVsToon.toFixed(1)}% vs TOON)`);

    for (let i = 0; i < COMPARISON_ORDER.length; i++) {
        const formatName = COMPARISON_ORDER[i];
        const total = flatOnly.reduce((sum, r) => sum + r.formats[formatName].tokens, 0);
        const isLast = i === COMPARISON_ORDER.length - 1;
        lines.push(`   ${formatComparisonLine(flatToonTotal, total, formatName, isLast)}`);
    }
    lines.push('```');
    lines.push('');

    // Overall Summary
    lines.push('## Overall Summary');
    lines.push('');

    const totalToon = results.reduce((sum, r) => sum + r.formats.toon.tokens, 0);
    const totalDsr = results.reduce((sum, r) => sum + r.formats.dsr.tokens, 0);
    const totalJson = results.reduce((sum, r) => sum + r.formats['json-pretty'].tokens, 0);
    const totalJsonCompact = results.reduce((sum, r) => sum + r.formats['json-compact'].tokens, 0);
    const totalYaml = results.reduce((sum, r) => sum + r.formats.yaml.tokens, 0);
    const totalXml = results.reduce((sum, r) => sum + r.formats.xml.tokens, 0);

    lines.push('| Format | Total Tokens | vs JSON | vs TOON |');
    lines.push('|--------|-------------|---------|---------|');
    lines.push(`| JSON | ${totalJson.toLocaleString()} | — | +${((totalJson - totalToon) / totalToon * 100).toFixed(1)}% |`);
    lines.push(`| JSON compact | ${totalJsonCompact.toLocaleString()} | −${((totalJson - totalJsonCompact) / totalJson * 100).toFixed(1)}% | +${((totalJsonCompact - totalToon) / totalToon * 100).toFixed(1)}% |`);
    lines.push(`| YAML | ${totalYaml.toLocaleString()} | −${((totalJson - totalYaml) / totalJson * 100).toFixed(1)}% | +${((totalYaml - totalToon) / totalToon * 100).toFixed(1)}% |`);
    lines.push(`| XML | ${totalXml.toLocaleString()} | +${((totalXml - totalJson) / totalJson * 100).toFixed(1)}% | +${((totalXml - totalToon) / totalToon * 100).toFixed(1)}% |`);
    lines.push(`| **TOON** | **${totalToon.toLocaleString()}** | **−${((totalJson - totalToon) / totalJson * 100).toFixed(1)}%** | — |`);
    const dsrVsToon = ((totalDsr - totalToon) / totalToon * 100);
    const dsrVsJson = ((totalJson - totalDsr) / totalJson * 100);
    lines.push(`| **DX Serializer** | **${totalDsr.toLocaleString()}** | **−${dsrVsJson.toFixed(1)}%** | **${dsrVsToon >= 0 ? '+' : ''}${dsrVsToon.toFixed(1)}%** |`);
    lines.push('');

    // Key findings
    lines.push('## Key Findings');
    lines.push('');
    if (dsrVsToon < 0) {
        lines.push(`✅ **DX Serializer saves ${Math.abs(dsrVsToon).toFixed(1)}% more tokens than TOON** across all datasets`);
    } else {
        lines.push(`📊 DX Serializer uses ${dsrVsToon.toFixed(1)}% more tokens than TOON across all datasets`);
    }
    lines.push(`✅ Both formats significantly outperform JSON (−${dsrVsJson.toFixed(1)}% for DSR, −${((totalJson - totalToon) / totalJson * 100).toFixed(1)}% for TOON)`);
    lines.push('');

    // Detailed examples
    lines.push('<details>');
    lines.push('<summary><strong>Show detailed format examples</strong></summary>');
    lines.push('');

    // Show analytics example
    const analyticsResult = results.find(r => r.dataset.name === 'analytics');
    if (analyticsResult) {
        lines.push('### 📈 Time-series analytics data (first 5 records)');
        lines.push('');
        lines.push('**JSON:**');
        lines.push('```json');
        seed = 12345;
        const sampleData = { metrics: generateAnalyticsData(5) };
        lines.push(JSON.stringify(sampleData, null, 2));
        lines.push('```');
        lines.push('');
        lines.push('**TOON:**');
        lines.push('```');
        lines.push(toToon(sampleData));
        lines.push('```');
        lines.push('');
        lines.push('**DX Serializer (.dsr):**');
        lines.push('```');
        lines.push(toDsr(sampleData));
        lines.push('```');
        lines.push('');
    }

    // Show nested config example
    const configResult = results.find(r => r.dataset.name === 'nested-config');
    if (configResult) {
        lines.push('### 🧩 Deeply nested configuration (partial)');
        lines.push('');
        seed = 12345;
        const config = generateNestedConfig();
        const partialConfig = {
            environment: config.environment,
            version: config.version,
            database: {
                host: config.database.host,
                port: config.database.port,
                pool: config.database.pool,
            },
        };
        lines.push('**JSON:**');
        lines.push('```json');
        lines.push(JSON.stringify(partialConfig, null, 2));
        lines.push('```');
        lines.push('');
        lines.push('**TOON:**');
        lines.push('```');
        lines.push(toToon(partialConfig));
        lines.push('```');
        lines.push('');
        lines.push('**DX Serializer (.dsr):**');
        lines.push('```');
        lines.push(toDsr(partialConfig));
        lines.push('```');
    }

    lines.push('');
    lines.push('</details>');
    lines.push('');

    return lines.join('\n');
}

function printConsoleReport(results) {
    console.log('╔══════════════════════════════════════════════════════════════════════════════════════╗');
    console.log('║                    DX SERIALIZER vs TOON TOKEN EFFICIENCY                            ║');
    console.log('║                    Testing against TOON\'s real-world datasets                        ║');
    console.log('╚══════════════════════════════════════════════════════════════════════════════════════╝');
    console.log('');

    console.log('┌────────────────────────────────────────┬──────────┬──────────┬──────────┬───────────┐');
    console.log('│ Dataset                                │ TOON     │ DSR      │ JSON     │ DSR vs TOON│');
    console.log('├────────────────────────────────────────┼──────────┼──────────┼──────────┼───────────┤');

    for (const result of results) {
        const name = `${result.dataset.emoji} ${result.dataset.description}`.substring(0, 38).padEnd(38);
        const toon = result.formats.toon.tokens.toLocaleString().padStart(8);
        const dsr = result.formats.dsr.tokens.toLocaleString().padStart(8);
        const json = result.formats['json-pretty'].tokens.toLocaleString().padStart(8);
        const diff = ((result.formats.dsr.tokens - result.formats.toon.tokens) / result.formats.toon.tokens * 100);
        const diffStr = (diff >= 0 ? '+' : '') + diff.toFixed(1) + '%';
        console.log(`│ ${name} │${toon} │${dsr} │${json} │${diffStr.padStart(10)} │`);
    }

    console.log('├────────────────────────────────────────┼──────────┼──────────┼──────────┼───────────┤');

    const totalToon = results.reduce((sum, r) => sum + r.formats.toon.tokens, 0);
    const totalDsr = results.reduce((sum, r) => sum + r.formats.dsr.tokens, 0);
    const totalJson = results.reduce((sum, r) => sum + r.formats['json-pretty'].tokens, 0);
    const totalDiff = ((totalDsr - totalToon) / totalToon * 100);

    console.log(`│ ${'TOTAL'.padEnd(38)} │${totalToon.toLocaleString().padStart(8)} │${totalDsr.toLocaleString().padStart(8)} │${totalJson.toLocaleString().padStart(8)} │${((totalDiff >= 0 ? '+' : '') + totalDiff.toFixed(1) + '%').padStart(10)} │`);
    console.log('└────────────────────────────────────────┴──────────┴──────────┴──────────┴───────────┘');
    console.log('');

    console.log('Summary:');
    console.log(`  • TOON saves ${((totalJson - totalToon) / totalJson * 100).toFixed(1)}% vs JSON`);
    console.log(`  • DX Serializer saves ${((totalJson - totalDsr) / totalJson * 100).toFixed(1)}% vs JSON`);
    if (totalDiff < 0) {
        console.log(`  • DX Serializer saves ${Math.abs(totalDiff).toFixed(1)}% MORE tokens than TOON! 🎉`);
    } else {
        console.log(`  • DX Serializer uses ${totalDiff.toFixed(1)}% more tokens than TOON`);
    }
    console.log('');
}

// ============================================================================
// MAIN
// ============================================================================

function main() {
    console.log('Running DX Serializer Full Token Efficiency Benchmark...\n');
    console.log('Generating datasets (same as TOON benchmarks)...\n');

    const results = runBenchmark();

    // Print console report
    printConsoleReport(results);

    // Generate and save markdown report
    const report = generateMarkdownReport(results);
    const reportPath = path.join(__dirname, 'token-efficiency-full.md');
    fs.writeFileSync(reportPath, report);

    console.log(`Full report saved to: ${reportPath}`);

    // Also save individual DSR files for reference
    const dsrDir = path.join(__dirname, 'datasets');
    if (!fs.existsSync(dsrDir)) {
        fs.mkdirSync(dsrDir, { recursive: true });
    }

    for (const result of results) {
        const dsrPath = path.join(dsrDir, `${result.dataset.name}.dsr`);
        fs.writeFileSync(dsrPath, result.formats.dsr.content);

        const toonPath = path.join(dsrDir, `${result.dataset.name}.toon`);
        fs.writeFileSync(toonPath, result.formats.toon.content);
    }

    console.log(`Dataset files saved to: ${dsrDir}/`);
}

main();
