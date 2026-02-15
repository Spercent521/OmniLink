pub const STYLE_CSS: &str = r#"* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: #333;
    min-height: 100vh;
    padding: 20px;
}

.container {
    max-width: 900px;
    margin: 0 auto;
    background: white;
    border-radius: 12px;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    min-height: 100vh;
}

header {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    padding: 40px 20px;
    text-align: center;
}

header h1 {
    font-size: 2.5em;
    margin-bottom: 10px;
    font-weight: 700;
}

header p {
    font-size: 1.1em;
    opacity: 0.9;
}

main {
    flex: 1;
    padding: 40px 20px;
}

.section {
    margin-bottom: 40px;
    padding-bottom: 30px;
    border-bottom: 1px solid #eee;
}

.section:last-child {
    border-bottom: none;
}

.section h2 {
    font-size: 1.5em;
    margin-bottom: 20px;
    color: #333;
}

.info-box {
    background: #f5f7fa;
    padding: 20px;
    border-radius: 8px;
    border-left: 4px solid #667eea;
}

.info-box p {
    margin: 10px 0;
    font-size: 1em;
}

.peers-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 15px;
}

.peer-card {
    background: white;
    border: 2px solid #ddd;
    border-radius: 8px;
    padding: 15px;
    cursor: pointer;
    transition: all 0.3s ease;
    text-align: center;
}

.peer-card:hover {
    border-color: #667eea;
    box-shadow: 0 5px 15px rgba(102, 126, 234, 0.2);
    transform: translateY(-2px);
}

.peer-card.active {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    border-color: #667eea;
}

.peer-card .name {
    font-weight: 600;
    font-size: 1.1em;
    margin-bottom: 5px;
}

.peer-card .ip {
    font-size: 0.9em;
    opacity: 0.8;
}

.target-box {
    background: #f0f4ff;
    padding: 20px;
    border-radius: 8px;
    border: 2px solid #667eea;
    text-align: center;
}

.target-box p {
    font-size: 1.2em;
    font-weight: 600;
    color: #667eea;
}

.btn {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    border: none;
    padding: 12px 24px;
    border-radius: 8px;
    font-size: 1em;
    cursor: pointer;
    transition: all 0.3s ease;
    font-weight: 600;
}

.btn:hover {
    transform: translateY(-2px);
    box-shadow: 0 10px 20px rgba(102, 126, 234, 0.3);
}

.btn-danger {
    background: linear-gradient(135deg, #f093fb 0%, #f5576c 100%);
}

.btn-danger:hover {
    box-shadow: 0 10px 20px rgba(245, 87, 108, 0.3);
}

.danger {
    background: #fff5f5;
    border: 2px solid #f5576c;
    border-radius: 8px;
    padding: 20px;
}

.note {
    font-size: 0.9em;
    color: #666;
    margin-top: 10px;
    margin-bottom: 0;
}

footer {
    background: #f5f7fa;
    padding: 20px;
    text-align: center;
    color: #999;
    border-top: 1px solid #eee;
}

@media (max-width: 600px) {
    header h1 {
        font-size: 1.8em;
    }

    main {
        padding: 20px 10px;
    }

    .peers-list {
        grid-template-columns: 1fr;
    }

    .container {
        border-radius: 0;
    }
}

.loading {
    display: inline-block;
    animation: spin 1s linear infinite;
}

@keyframes spin {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
}
"#;
