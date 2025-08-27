#!/bin/bash
#
# GitHub Push Script for SSH Tunnel Server
#

set -e

echo "=== Preparing GitHub Repository ==="

# Add all files
git add .

# Create initial commit
git commit -m "Initial commit: SSH tunnel server with auto-reconnect

- Implemented server-side HTTP API for tunnel management  
- Created client-side registration and authentication
- Added SSH tunnel establishment with auto-reconnect
- Included GitHub Actions for cross-compilation
- Added Docker support and deployment scripts

Features:
✅ Server actively connects to client (reverse tunnel)
✅ Ed25519 key-based authentication
✅ Automatic reconnection with exponential backoff
✅ REST API for tunnel management
✅ Port forwarding (Server:6006 -> Client:6006)
✅ Heartbeat monitoring and health checks"

echo ""
echo "Repository prepared! Next steps:"
echo ""
echo "1. Create a GitHub repository at: https://github.com/new"
echo "2. Copy the repository URL (e.g., https://github.com/username/repo.git)"
echo "3. Run the following commands:"
echo ""
echo "   git remote add origin https://github.com/YOUR_USERNAME/YOUR_REPO.git"
echo "   git branch -M main"
echo "   git push -u origin main"
echo ""
echo "4. After pushing, GitHub Actions will automatically build Linux binaries"
echo "5. Check the 'Actions' tab on GitHub to see the build progress"
echo "6. Download the built binaries from the 'Artifacts' section"

echo ""
echo "Current branch: $(git branch --show-current)"
echo "Files staged: $(git diff --cached --name-only | wc -l)"
echo "Ready to push!"