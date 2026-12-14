# Style: agenthub

Isometric office where every character is a raccoon. Original art, inspired by the isometric chat rooms of the 2000s.

## Summary of the theme

- Fur is a cool gray that stands out from the blue floor; mask, paws and tail rings are dark; brow and muzzle are cream.
- The outfit is a sitcom character, told by hair, clothes and one prop. Orange and blue stay out of the outfits: they identify the CLI in the app.
- `lamp` yellow is the accent, used once per character at most.

## Specifications the theme cannot express

- Resolution: frames of 64x80, character about 48x64, feet on row 74, exported at scale 1. The app enlarges by whole numbers.
- Tiles are 64x32. Characters face down-right (`front`) or up-right (`back`); the app mirrors them for the other two directions.
- Edges: hard alpha, 1 px `ink` outline around each body part.
- Light comes from the top left: each part has a lit edge on that side and a dark edge on the other.
- Layering, front view: tail, legs, body, head, arms. Back view: legs, arms, body, head, tail.
- Motion: 4 frames for each of idle, walk and work. Body moves at most 1 px while idle.

## Room pieces

- Every piece is one image, anchored by its footprint: the image is as wide as the footprint, and its last row is the front corner of it. Mirroring a piece turns it from down-right to down-left.
- `wall` and `door` have two frames, for the up-left and the up-right side of the floor. Each covers one tile edge, and its last row is the lowest point of that edge.
- The desk goes on the tile in front of whoever works at it. The worker stands 12 px closer to it than the center of their own tile, so that the hands reach the laptop.
- Walls are warm and light so that the gray fur stands out from them as well.
