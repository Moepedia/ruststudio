#!/bin/bash
# Integration test: Binary write + Physics playtest roundtrip

set -e

RUSTSTUDIO="./target/release/ruststudio"
TEST_DIR="/tmp/ruststudio_test"

echo "🧪 RustStudio Binary Write & Physics Playtest Integration Test"
echo "=============================================================="
echo ""

# Setup
mkdir -p "$TEST_DIR"
cd "$TEST_DIR"

# Test 1: Binary Write & Reload Roundtrip
echo "📝 Test 1: Binary Write & Reload Roundtrip"
echo "==========================================="

cat > test_binary.txt << 'EOF'
new
create Part Floor
set Position 0 0 0
set Size 100 1 100
set Anchored true
create Part Box
set Position 50 10 50
set Size 2 2 2
set Anchored false
saveb place_binary.rbxl
load place_binary.rbxl
tree
save place_roundtrip.rbxlx
exit
EOF

echo "Running: create floor, box, save binary, reload, save XML..."
$RUSTSTUDIO < test_binary.txt > test_binary.log 2>&1

if grep -q "✅ Saved to place_binary.rbxl" test_binary.log; then
    echo "✅ Binary save successful"
else
    echo "❌ Binary save failed"
    cat test_binary.log
    exit 1
fi

if grep -q "✅ Loaded.*instances" test_binary.log; then
    echo "✅ Binary reload successful"
else
    echo "❌ Binary reload failed"
    cat test_binary.log
    exit 1
fi

if [ -f "place_binary.rbxl" ]; then
    echo "✅ Binary file created: $(ls -lh place_binary.rbxl | awk '{print $5}')"
else
    echo "❌ Binary file not found"
    exit 1
fi

echo ""

# Test 2: Physics Playtest
echo "📝 Test 2: Physics Playtest Simulation"
echo "======================================"

cat > test_physics.txt << 'EOF'
new
create Part Baseplate
set Position 0 0 0
set Size 100 1 100
set Anchored true
create Part Box
set Position 50 10 50
set Size 2 2 2
set Anchored false
playtest 2.0
props
exit
EOF

echo "Running: create baseplate, box above it, run playtest for 2 seconds..."
$RUSTSTUDIO < test_physics.txt > test_physics.log 2>&1

if grep -q "▶️  Starting physics playtest" test_physics.log; then
    echo "✅ Playtest started"
else
    echo "❌ Playtest failed to start"
    cat test_physics.log
    exit 1
fi

if grep -q "✅ Physics simulation completed" test_physics.log; then
    echo "✅ Playtest completed"
else
    echo "❌ Playtest did not complete"
    cat test_physics.log
    exit 1
fi

if grep -q "Frame 0:" test_physics.log; then
    echo "✅ Physics frames logged"
else
    echo "❌ No frame logs found"
    cat test_physics.log
    exit 1
fi

echo ""

# Test 3: Property Verification After Playtest
echo "📝 Test 3: Scene State After Playtest"
echo "====================================="

if grep -q "Position:" test_physics.log; then
    echo "✅ Position property present after playtest"
else
    echo "❌ Position property missing"
    cat test_physics.log
    exit 1
fi

echo ""

# Cleanup
cd /
rm -rf "$TEST_DIR"

echo "🎉 All Tests Passed!"
echo "===================="
echo ""
echo "Summary:"
echo "  ✅ Binary write support working"
echo "  ✅ Binary reload working"
echo "  ✅ Physics playtest working"
echo "  ✅ Scene state preserved"
