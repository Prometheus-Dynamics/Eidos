# AprilTag 36h11 close, steep tag

`close_steep_id16.pgm`: one 1280x800 grey frame from a live camera recording (bright exposure,
frame mean about 148), cropped to the 320x368 region at (336, 128) that holds the tag. AprilTag
36h11 tag 16 fills about 240 x 280 px (cells about 30 px) on a steep view, with its outer corners
near (41, 29), (282, 54), (267, 334) and (66, 259) in the crop. The bilinear blend of those
corners puts the cell centres up to half a cell off the tag's projection, so a decoder that reads
the grid only bilinearly finds no code on this tag.
