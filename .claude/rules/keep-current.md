# Writing is current, or it is reported

A written piece of information that is no longer true is a **false pointer**: a human or an agent
follows it, and it takes them to the wrong place, with consequences that can be serious. This holds
for everything written: `CLAUDE.md`, rules, docs, READMEs, ADRs, code comments, names, tests that
claim to guard something.

- **A change updates, in the same turn, everything written that it makes false.**
- **False or stale writing you come across is reported**, even outside the task's scope: tell the
  author what is wrong and why. They decide on the fix.
- **A test that passes without checking anything** (missing folder, empty list) is false writing:
  its green claims a guarantee that does not exist.
