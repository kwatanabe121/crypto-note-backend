FROM postgres:18-bookworm

ADD https://truststore.pki.rds.amazonaws.com/global/global-bundle.pem /opt/rds-ca.pem

COPY init.sql /opt/init.sql

ENTRYPOINT ["psql"]
CMD ["-X", "-w", "-v", "ON_ERROR_STOP=1", "--single-transaction", "-f", "/opt/init.sql"]
