# The PHP oracle: the PHP version the recorded vectors come from. Recording
# and comparison only; never deployed.
FROM php:8.4.27-cli-bookworm

# /work is this repository (read-only); recorders load phpcr/phpcr from
# /work/upstream/phpcr/phpcr (scripts/fetch-upstream.sh).
WORKDIR /work
ENTRYPOINT ["php", "-d", "display_errors=stderr"]
