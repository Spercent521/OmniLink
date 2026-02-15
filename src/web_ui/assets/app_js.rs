pub const APP_JS: &str = r#"// OmniLink Web UI JavaScript

const API_BASE = '/api';

// Initialize on page load
document.addEventListener('DOMContentLoaded', async () => {
    await loadDeviceInfo();
    await loadPeers();
    await loadTarget();
    setupEventListeners();
});

// ============================================================================
// API Calls
// ============================================================================

async function loadDeviceInfo() {
    try {
        const response = await fetch(`${API_BASE}/device`);
        const data = await response.json();
        
        document.getElementById('device-name').textContent = data.name;
        document.getElementById('device-id').textContent = data.id.substring(0, 8) + '...';
    } catch (err) {
        console.error('Failed to load device info:', err);
    }
}

async function loadPeers() {
    try {
        const response = await fetch(`${API_BASE}/peers`);
        const data = await response.json();
        
        const list = document.getElementById('peers-list');
        
        if (data.peers.length === 0) {
            list.innerHTML = '<p style="color: #999; grid-column: 1/-1;">No peers configured. Edit peers.toml to add devices.</p>';
            return;
        }
        
        list.innerHTML = data.peers.map(peer => `
            <div class="peer-card" onclick="selectTarget('${peer.name}')">
                <div class="name">${peer.name}</div>
                <div class="ip">${peer.ip}:${peer.port}</div>
                <div style="margin-top: 8px; font-size: 0.8em; opacity: 0.7;">
                    ${peer.reachable ? '✓ Online' : '✗ Offline'}
                </div>
            </div>
        `).join('');
        
        // Mark current target as active
        await highlightCurrentTarget();
    } catch (err) {
        console.error('Failed to load peers:', err);
    }
}

async function loadTarget() {
    try {
        const response = await fetch(`${API_BASE}/target`);
        const data = await response.json();
        
        const target = data.current_target === 'none' ? null : data.current_target;
        if (target) {
            document.querySelector('.target-box p').textContent = `📍 Controlling: ${target}`;
        } else {
            document.querySelector('.target-box p').textContent = 'No target selected';
        }
    } catch (err) {
        console.error('Failed to load target:', err);
    }
}

async function selectTarget(peerName) {
    try {
        const response = await fetch(`${API_BASE}/target`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ peer_name: peerName }),
        });
        
        if (response.ok) {
            await loadTarget();
            await highlightCurrentTarget();
        }
    } catch (err) {
        console.error('Failed to select target:', err);
    }
}

async function resetToDefaults() {
    if (!confirm('Are you sure? This will reset all configuration to defaults.')) {
        return;
    }
    
    try {
        const response = await fetch(`${API_BASE}/reset`, {
            method: 'POST',
        });
        
        if (response.ok) {
            alert('Reset to defaults completed!');
            await loadPeers();
            await loadTarget();
        }
    } catch (err) {
        console.error('Reset failed:', err);
        alert('Reset failed: ' + err.message);
    }
}

// ============================================================================
// UI Utilities
// ============================================================================

async function highlightCurrentTarget() {
    const response = await fetch(`${API_BASE}/target`);
    const data = await response.json();
    const currentTarget = data.current_target === 'none' ? null : data.current_target;
    
    document.querySelectorAll('.peer-card').forEach(card => {
        card.classList.remove('active');
        if (card.querySelector('.name').textContent === currentTarget) {
            card.classList.add('active');
        }
    });
}

function setupEventListeners() {
    const resetBtn = document.getElementById('reset-btn');
    if (resetBtn) {
        resetBtn.addEventListener('click', resetToDefaults);
    }
}

// Refresh every 5 seconds
setInterval(loadPeers, 5000);
setInterval(loadTarget, 5000);
"#;
