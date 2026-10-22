#!/bin/bash
LOCALSTACK_URL=http://localstack:4566
LOCALSTACK_PROFILE=localstack

DEV_BUCKET_NAME=minobox-dev-content-payloads
PROD_BUCKET_NAME=minobox-prod-content-payloads

aws s3 --endpoint-url=${LOCALSTACK_URL} --profile ${LOCALSTACK_PROFILE} mb s3://${DEV_BUCKET_NAME}
aws s3 --endpoint-url=${LOCALSTACK_URL} --profile ${LOCALSTACK_PROFILE} mb s3://${PROD_BUCKET_NAME}
