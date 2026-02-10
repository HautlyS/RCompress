#!/bin/bash
# RCompress Test Suite

set -e

echo "🧪 RCompress Test Suite"
echo "======================="
echo ""

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m'

# Create test directory
TEST_DIR="test_output"
rm -rf $TEST_DIR
mkdir -p $TEST_DIR

echo "📦 Creating test images..."
python3 << 'EOF'
from PIL import Image
import os

os.makedirs('test_output', exist_ok=True)

# Create test images
for i in range(5):
    img = Image.new('RGB', (1920, 1080), (255-i*40, 100+i*30, 150))
    img.save(f'test_output/test_{i+1}.jpg', quality=95)
    
print("✅ Created 5 test images")
EOF

echo ""
echo "🔨 Building release binaries..."
cargo build --release -p rcompress-cli -q

echo ""
echo "📊 Test 1: Single file compression"
ORIGINAL_SIZE=$(stat -f%z test_output/test_1.jpg 2>/dev/null || stat -c%s test_output/test_1.jpg)
./target/release/rcompress --input test_output/test_1.jpg --quality 75 --format webp
COMPRESSED_SIZE=$(stat -f%z test_output/test_1-compressed.webp 2>/dev/null || stat -c%s test_output/test_1-compressed.webp)

if [ $COMPRESSED_SIZE -lt $ORIGINAL_SIZE ]; then
    echo -e "${GREEN}✅ PASS${NC}: Output smaller than input ($ORIGINAL_SIZE → $COMPRESSED_SIZE bytes)"
else
    echo -e "${RED}❌ FAIL${NC}: Output not smaller"
    exit 1
fi

echo ""
echo "📊 Test 2: Batch compression (parallel)"
./target/release/rcompress --input test_output --quality 80 --parallel --format webp

echo ""
echo "📊 Test 3: Presets"
./target/release/rcompress presets

echo ""
echo "📊 Test 4: Stats"
./target/release/rcompress stats --path test_output

echo ""
echo -e "${GREEN}✅ All tests passed!${NC}"
echo ""
echo "📁 Test files in: $TEST_DIR"
echo "🧹 Clean up with: rm -rf $TEST_DIR"
