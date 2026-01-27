#!/bin/bash
set -e

DEST_DIR="$1"

if [ -z "$DEST_DIR" ]; then
    echo "Usage: $0 <path_to_ios_project_root>"
    exit 1
fi

if [ ! -d "$DEST_DIR" ]; then
    echo "Error: Directory '$DEST_DIR' does not exist."
    exit 1
fi

FRAMEWORK_DEST="$DEST_DIR/SomaLib"
mkdir -p "$FRAMEWORK_DEST"

echo "Installing artifacts to $FRAMEWORK_DEST..."

# Copy XCFramework
cp -R ios_dist/SomaIos.xcframework "$FRAMEWORK_DEST/"

# Copy Swift bindings
cp ios_dist/soma_ios.swift "$FRAMEWORK_DEST/"

echo "--------------------------------------------------------"
echo "✅ Installation successful!"
echo ""
echo "Xcode Integration Steps:"
echo "1. Open your project in Xcode."
echo "2. Drag the 'SomaLib' folder from Finder into your project navigator."
echo "   - Ensure 'Copy items if needed' is unchecked (since we already copied them)."
echo "   - Ensure 'Create groups' is selected."
echo "   - Check your target in 'Add to targets'."
echo "3. Select your App Target -> General -> Frameworks, Libraries, and Embedded Content."
echo "   - Verify 'SomaIos.xcframework' is present and set to 'Embed & Sign'."
echo "4. Go to 'Build Phases' -> 'Link Binary With Libraries' and add:"
echo "   - CoreAudio.framework"
echo "   - AudioToolbox.framework"
echo "   - AVFoundation.framework"
echo "5. In your Swift code, you can now use 'SomaPlayer'."
echo "   (Note: You might need to add 'import SomaIos' if the module map is picked up as a module, "
echo "    or just use the generated Swift file which wraps the C-interop)."
echo "--------------------------------------------------------"
