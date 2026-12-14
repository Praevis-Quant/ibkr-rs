# Agent guidance

## AWS and test hosts

Follow the controller's [Consumer AWS rules](https://github.com/datopsis/aws-infrastructure/blob/df12839c522fafd19cf9a3bd8cb44ffcb91bf3e7/docs/CONSUMER-AWS-RULES.md) and route AWS needs through the Praevis-Quant Coordinator using opaque resource handles. Agents may write code, use synthetic fixtures, run offline tests and request resource contracts. Joey's approved owner-controlled executor handles live AWS operations. Agents must never operate AWS resources or request or hold AWS credentials. Keep AWS identifiers, keys, signed URLs and private or licensed data out of prompts, Git and artifacts.

Linux SSH and Windows test-host access is guest testing only. Each host requires explicit approval covering key custody, privileges, connectivity, allowed tests and lease. Guest access carries no AWS authority, instance role or cloud-held keys. No host had been approved as of controller revision `df12839`.

S3 inputs are intended to be immutable. Enforcement is unverified. Do not create a second copy, backups or replication. Keep any AWS-facing tools as reviewed artifacts with fake-CLI tests, and document live execution for the approved owner-controlled executor.
