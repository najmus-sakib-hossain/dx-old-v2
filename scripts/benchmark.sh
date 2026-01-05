#!/bin/bash
#
# DX Benchmark Script
# Benchmarks both DX Serializer and DX Markdown
#

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Default paths
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
CLI_PATH="$ROOT_DIR/target/release/dx-cli"
ESSENCE_DIR="$ROOT_DIR/essence"
OUTPUT_DIR="$ROOT_DIR/.dx/benchmarks"

# Parse arguments
VERBOSE=false
BUILD=false
OUTPUT_FORMAT="text"

print_usage() {
    echo "Usage: $0 [OPTIONS]"
    echo ""
    echo "Options:"
    echo "  -b, --build       Build the CLI before running benchmarks"
    echo "  -v, --verbose     Show detailed output"
    echo "  -o, --output DIR  Output directory for results (default: .dx/benchmarks)"
    echo "  -f, --format FMT  Output format: text, json, markdown (default: text)"
    echo "  -h, --help        Show this help message"
    echo ""
    echo "Examples:"
    echo "  $0                    Run benchmarks with existing CLI"
    echo "  $0 -b                 Build CLI and run benchmarks"
    echo "  $0 -v -f markdown     Verbose output in markdown format"
}

while [[ $# -gt 0 ]]; do
    case $1 in
        -b|--build)
            BUILD=true
            shift
            ;;
        -v|--verbose)
            VERBOSE=true
            shift
            ;;
        -o|--output)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        -f|--format)
            OUTPUT_FORMAT="$2"
            shift 2
            ;;
        -h|--help)
            print_usage
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            print_usage
            exit 1
            ;;
    esac
done

# Print header
echo ""
echo -e "${CYAN}================================================================${NC}"
echo -e "${CYAN}                    DX BENCHMARK SUITE                          ${NC}"
echo -e "${CYAN}================================================================${NC}"
echo ""

# Build if requested
if [ "$BUILD" = true ]; then
    echo -e "${YELLOW}[*] Building DX CLI...${NC}"
    cd "$ROOT_DIR"
    cargo build --release --package dx-cli 2>&1 | tail -5
    echo -e "${GREEN}[+] Build complete${NC}"
    echo ""
fi

# Check CLI exists
if [ ! -f "$CLI_PATH" ]; then
    echo -e "${RED}[!] CLI not found at $CLI_PATH${NC}"
    echo -e "${YELLOW}    Run with -b flag to build first${NC}"
    exit 1
fi

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Get timestamp
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")

echo -e "${BLUE}[*] Configuration:${NC}"
echo "    CLI:        $CLI_PATH"
echo "    Input:      $ESSENCE_DIR"
echo "    Output:     $OUTPUT_DIR"
echo "    Timestamp:  $TIMESTAMP"
echo ""

# ============================================================================
# DX MARKDOWN BENCHMARK
# ============================================================================

echo -e "${CYAN}----------------------------------------------------------------${NC}"
echo -e "${CYAN}                   DX MARKDOWN BENCHMARK                        ${NC}"
echo -e "${CYAN}----------------------------------------------------------------${NC}"
echo ""

DXM_OUTPUT="$OUTPUT_DIR/dxm_benchmark_$TIMESTAMP.md"

echo -e "${YELLOW}[*] Running DX Markdown benchmark...${NC}"
"$CLI_PATH" dxm benchmark "$ESSENCE_DIR" > "$DXM_OUTPUT" 2>&1

# Extract summary
DXM_FILES=$(grep -oP 'Files: \K\d+' "$DXM_OUTPUT" 2>/dev/null || echo "?")
DXM_SAVINGS=$(grep -oP 'Average savings \(cl100k\): \K[\d.]+%' "$DXM_OUTPUT" 2>/dev/null || echo "?")

echo -e "${GREEN}[+] DX Markdown Results:${NC}"
echo "    Files processed:  $DXM_FILES"
echo "    Average savings:  $DXM_SAVINGS"
echo "    Report saved to:  $DXM_OUTPUT"
echo ""

if [ "$VERBOSE" = true ]; then
    echo -e "${BLUE}--- Tokenizer Summary ---${NC}"
    grep -A 10 "## Tokenizer Summary" "$DXM_OUTPUT" | head -15
    echo ""
fi

# ============================================================================
# DX SERIALIZER BENCHMARK
# ============================================================================

echo -e "${CYAN}----------------------------------------------------------------${NC}"
echo -e "${CYAN}                  DX SERIALIZER BENCHMARK                       ${NC}"
echo -e "${CYAN}----------------------------------------------------------------${NC}"
echo ""

DXS_OUTPUT="$OUTPUT_DIR/dxs_benchmark_$TIMESTAMP.md"

echo -e "${YELLOW}[*] Running DX Serializer benchmark...${NC}"
"$CLI_PATH" dxs benchmark "$ESSENCE_DIR" > "$DXS_OUTPUT" 2>&1

# Extract summary
DXS_FILES=$(grep -oP 'Files: \K\d+' "$DXS_OUTPUT" 2>/dev/null || echo "?")
DXS_SAVINGS=$(grep -oP 'Avg Savings.*\K[\d.]+%' "$DXS_OUTPUT" 2>/dev/null | head -1 || echo "?")

echo -e "${GREEN}[+] DX Serializer Results:${NC}"
echo "    Files processed:  $DXS_FILES"
echo "    Average savings:  $DXS_SAVINGS"
echo "    Report saved to:  $DXS_OUTPUT"
echo ""

if [ "$VERBOSE" = true ]; then
    echo -e "${BLUE}--- Model Summary ---${NC}"
    grep -A 8 "SUMMARY BY MODEL" "$DXS_OUTPUT" | head -10
    echo ""
fi

# ============================================================================
# COMBINED SUMMARY
# ============================================================================

echo -e "${CYAN}================================================================${NC}"
echo -e "${CYAN}                      BENCHMARK SUMMARY                         ${NC}"
echo -e "${CYAN}================================================================${NC}"
echo ""

SUMMARY_FILE="$OUTPUT_DIR/summary_$TIMESTAMP.md"

cat > "$SUMMARY_FILE" << EOF
# DX Benchmark Summary

**Date:** $(date +"%Y-%m-%d %H:%M:%S")
**Input Directory:** $ESSENCE_DIR

## Results

| Component      | Files | Average Savings |
|----------------|-------|-----------------|
| DX Markdown    | $DXM_FILES     | $DXM_SAVINGS            |
| DX Serializer  | $DXS_FILES     | $DXS_SAVINGS            |

## Reports

- DX Markdown: \`$DXM_OUTPUT\`
- DX Serializer: \`$DXS_OUTPUT\`

## Run Command

\`\`\`bash
$0 $@
\`\`\`
EOF

echo -e "${GREEN}+------------------+-------+-----------------+${NC}"
echo -e "${GREEN}| Component        | Files | Average Savings |${NC}"
echo -e "${GREEN}+------------------+-------+-----------------+${NC}"
printf "${NC}| %-16s | %5s | %15s |\n" "DX Markdown" "$DXM_FILES" "$DXM_SAVINGS"
printf "${NC}| %-16s | %5s | %15s |\n" "DX Serializer" "$DXS_FILES" "$DXS_SAVINGS"
echo -e "${GREEN}+------------------+-------+-----------------+${NC}"
echo ""

echo -e "${GREEN}[+] Summary saved to: $SUMMARY_FILE${NC}"
echo ""
echo -e "${CYAN}================================================================${NC}"
echo -e "${GREEN}                    BENCHMARK COMPLETE                          ${NC}"
echo -e "${CYAN}================================================================${NC}"
echo ""
