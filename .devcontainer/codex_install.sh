#!/bin/sh
curl -fsSL https://chatgpt.com/codex/install.sh | sh
cat ~/.profile | grep "export PATH=" >> ~/.bashrc
