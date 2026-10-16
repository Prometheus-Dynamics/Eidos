# AprilTag 16h5 wall frame

`wall.pgm`: one 1280x800 grey frame from an OV9782 camera through the PiSP ISP (8000 µs, gain
7.75, RAW8 readout with compressed temporal denoise), cropped to the 512x256 region at (576, 64)
that holds the tags. AprilTag 16h5 tags 1, 3 and 5 (about 20 px wide) are read on every frame of
the capture by the default tracked detector at the half-size level, at about (351, 84), (251, 176)
and (43, 136) in the crop. Tag 7, more oblique, is read on some frames.
