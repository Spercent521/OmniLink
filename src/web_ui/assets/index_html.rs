pub const INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>OmniLink - Device Controller</title>
    <link rel="stylesheet" href="/static/style.css">
</head>
<body>
    <div class="container">
        <header class="header">
            <h1>🔗 OmniLink</h1>
            <p>Peer-to-Peer Keyboard & Clipboard Sharing</p>
        </header>

        <main class="main">
            <!-- Device Info -->
            <section class="section">
                <h2>This Device</h2>
                <div id="device-info" class="info-box">
                    <p><strong>Name:</strong> <span id="device-name">Loading...</span></p>
                    <p><strong>ID:</strong> <span id="device-id">Loading...</span></p>
                </div>
            </section>

            <!-- Peers & Target Selection -->
            <section class="section">
                <h2>Connected Peers</h2>
                <div id="peers-list" class="peers-list">
                    <p>Loading...</p>
                </div>
            </section>

            <!-- Current Target -->
            <section class="section">
                <h2>Target Device</h2>
                <div id="target-display" class="target-box">
                    <p>No target selected</p>
                </div>
            </section>

            <!-- Recovery -->
            <section class="section danger">
                <h2>Danger Zone</h2>
                <button id="reset-btn" class="btn btn-danger">Reset to Defaults</button>
                <p class="note">This will clear all configuration and restart the service.</p>
            </section>
        </main>

        <footer class="footer">
            <p>&copy; 2026 OmniLink - Open Source</p>
        </footer>
    </div>

    <script src="/static/app.js"></script>
</body>
</html>
"#;
