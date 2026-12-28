#!/bin/bash
# What the icon starts: shows the keyboard, and starts it first if it isn't there.
cd "$(dirname "$0")" && { ./pkeys show 2>/dev/null || { ./desktop.sh & sleep 1; ./pkeys show; }; }
