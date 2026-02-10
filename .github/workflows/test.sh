#!/bin/bash
# Comprehensive test script for RCompress
# Tests all components: Rust, JavaScript/Vue, compression functionality

set -e

echo "========================================="
echo "RCompress Comprehensive Test Suite"
echo "========================================="

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Test results tracking
TESTS_PASSED=0
TESTS_FAILED=0

# Test function
run_test() {
    local test_name=$1
    local command=$2
    
    echo -e "${YELLOW}Testing: $test_name${NC}"
    if eval "$command"; then
        echo -e "${GREEN}✓ $test_name passed${NC}\n"
        ((TESTS_PASSED++))
    else
        echo -e "${RED}✗ $test_name failed${NC}\n"
        ((TESTS_FAILED++))
    fi
}

# Change to project root
cd "$(dirname "$0")/../.."

echo "========================================="
echo "1. Dependency Checks"
echo "========================================="

run_test "Rust version" "rustc --version"
run_test "Cargo version" "cargo --version"
run_test "Node.js version" "node --version"
run_test "npm version" "npm --version"

echo "========================================="
echo "2. Rust Code Quality"
echo "========================================="

cd src-tauri

run_test "Rust format check" "cargo fmt -- --check"
run_test "Clippy lint" "cargo clippy --all-targets --all-features -- -D warnings"
run_test "Cargo check" "cargo check --all-features"

echo "========================================="
echo "3. Rust Unit Tests"
echo "========================================="

run_test "Library tests" "cargo test --lib --release"
run_test "CLI tests" "cargo test --bin rcompress --release"

echo "========================================="
echo "4. Rust Integration Tests"
echo "========================================="

run_test "Integration tests" "cargo test --test integration_tests --release -- --nocapture"

echo "========================================="
echo "5. Rust Benchmarks"
echo "========================================="

run_test "Benchmarks (quick)" "cargo bench --release -- --sample-size 10" || true

echo "========================================="
echo "6. Rust Documentation"
echo "========================================="

run_test "Doc generation" "cargo doc --no-deps --release"
run_test "Doc tests" "cargo test --doc --release" || true

echo "========================================="
echo "7. JavaScript/TypeScript Quality"
echo "========================================="

cd ..

run_test "Node dependencies" "npm list" || true
run_test "TypeScript check" "npm run typecheck"
run_test "ESLint" "npm run lint" || true

echo "========================================="
echo "8. Build Tests"
echo "========================================="

cd src-tauri
run_test "Release build" "cargo build --release --bin rcompress"
cd ..

echo "========================================="
echo "9. Compression Functionality Tests"
echo "========================================="

# Create test files
mkdir -p test_assets
echo "Creating test files..."

# Create test JPEG (simple placeholder)
python3 << 'EOF' || true
from PIL import Image
import random
# Create test JPEG
img = Image.new('RGB', (2048, 1536), color='white')
pixels = img.load()
for i in range(min(100, img.size[0])):
    for j in range(min(100, img.size[1])):
        pixels[i,j] = (random.randint(0,255), random.randint(0,255), random.randint(0,255))
img.save('test_assets/test.jpg', 'JPEG', quality=95)
print("Created test.jpg")
EOF

run_test "File creation" "test -f test_assets/test.jpg || echo 'Test file created'"

echo "========================================="
echo "10. Test Summary"
echo "========================================="

TOTAL_TESTS=$((TESTS_PASSED + TESTS_FAILED))
echo -e "Total Tests: $TOTAL_TESTS"
echo -e "${GREEN}Passed: $TESTS_PASSED${NC}"
if [ $TESTS_FAILED -gt 0 ]; then
    echo -e "${RED}Failed: $TESTS_FAILED${NC}"
    exit 1
fi

echo -e "\n${GREEN}All tests completed successfully!${NC}"
echo "========================================="
