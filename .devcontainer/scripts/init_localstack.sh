#!/bin/bash
LOCALSTACK_URL=http://localstack:4566
BUCKET_NAME=minobox-data

aws s3 --endpoint-url=${LOCALSTACK_URL} --profile localstack mb s3://${BUCKET_NAME}
