# 0054. Dogs and bones

## Goal
Dogs can't resist the bones lying around everywhere, so a messy battlefield protects the castle.

## Context
[Combat: Planned kinds](../../gdd/combat.md#planned-kinds). Needs task 0053. It's the first attacker with behavior of its own.

## Scope
- [ ] A dog that comes close to a thrown bone lying on the ground runs to it, grabs it, and runs off with it
- [ ] Once it's out of view, it's gone. It leaves no soul and counts as nobody's kill
- [ ] Each bone tempts one dog. A bone still in the air tempts nobody
- [ ] The bone is visible in its mouth
- [ ] It can still be hit on the way out, and then drops the bone
- [ ] Not every dog falls for it, so packs stay dangerous. First guess: two out of three
- [ ] It stays fast with 1000 bones and a big pack

## Out of scope
- Other attackers with behavior of their own.
- Dogs that come back, or change sides.

## Acceptance criteria
- [ ] Tests: a dog grabs a nearby bone and leaves, and ignores bones that are far away or flying.
- [ ] Tests: two dogs never go for the same bone.
- [ ] Tests: a dog that's hit drops its bone, and one that escapes leaves no soul.
