# Moonwell
An original one-room turn-based adventure. Explore with the D-pad.
Contact begins a battle: A attacks, B spends a tonic to recover HP,
Select guards and boosts the next strike. Each victory awards experience
and a tonic. Defeat every foe, then reach the exit.
The third victory increases attack power. Guard does not stack.
HP and XP carry between stages in the same session; this is a
single-hero engine, not a party RPG. This example stays outside the
release showcase collection until its end-to-end replay passes.

```sh
makenes build --spec examples/moonwell/spec.json --levels examples/moonwell/levels.txt -o moonwell.nes
makenes validate moonwell.nes --strict
```

The controller-only campaign is exercised in the integration tests.
