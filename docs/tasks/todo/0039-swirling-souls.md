# 0039. Swirling souls

## Goal
Collected souls swirl to the castle instead of vanishing. Ghosts release their whole load near it, so a stream of souls pours in at once.

## Context
[Economy: Collecting souls](../../gdd/economy.md#collecting-souls). Builds on the renames in tasks 0032 and 0033.

## Scope
### Flight
- [ ] A soul picked up by the dark lord swirls to the castle and counts when it arrives
- [ ] It takes about a second at most, from any distance
- [ ] Ghosts release their souls near the castle, slightly staggered, so they form a stream
- [ ] Souls in flight can't be picked up again

### Feedback
- [ ] The castle glows brighter with every soul that arrives, then dims again
- [ ] Souls arriving in quick succession play at a rising pitch

## Out of scope
- The ritual circle and castle tiers.
- Priests intercepting souls.

## Acceptance criteria
- [ ] Tests: a soul counts exactly once, on arrival.
- [ ] Tests: a soul arrives in time from the edge of the plain.
- [ ] Tests: a ghost releases everything it carries, and can collect again.
