#!/bin/bash
curl -fsSL https://awscli.amazonaws.com/v2/install.sh | bash

mkdir -p ~/.aws
touch ~/.aws/config
touch ~/.aws/credentials

echo "[profile localstack]" >> ~/.aws/config
echo "region = ap-northeast-1" >> ~/.aws/config
echo "output = json" >> ~/.aws/config

echo "[localstack]" >> ~/.aws/credentials
echo "aws_access_key_id = Dummy" >> ~/.aws/credentials
echo "aws_secret_access_key = Dummy" >> ~/.aws/credentials
