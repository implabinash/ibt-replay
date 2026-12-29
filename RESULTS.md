# Results

## Test setup

| Item    | Detail                                       |
| ------- | -------------------------------------------- |
| CPU     | AMD Ryzen 5 7530U (12 threads)               |
| RAM     | 7.46 GiB available to WSL2                   |
| OS      | Ubuntu 26.04.1 LTS (x86_64) on WSL2          |
| Kernel  | 6.18.33.2-microsoft-standard-WSL2            |
| Network | localhost (server and probe on same machine) |

| Short name | Recording                                          |  Frames |
| ---------- | -------------------------------------------------- | ------: |
| Okayama    | `formulavee_okayama full 2026-12-10 19-44-23.ibt`  | 110,663 |
| Tsukuba    | `specracer_tsukuba 2kfull 2026-12-15 17-17-59.ibt` |  53,906 |

## Targets

| Measure     | Limit                              |
| ----------- | ---------------------------------- |
| p99 delay   | under 2 ms                         |
| Final drift | under 16.7 ms (one frame at 60 Hz) |

Every run received the `end` message, with 0 missing, 0 duplicated and 0 reordered frames.

## Okayama

Total time: 1844.37 s at 1x, 461.09 s at 4x. All delays and drift are in ms.

| Speed | Clients | Probe |  Mean |   p50 |   p95 |   p99 |    Max |  Drift |
| ----: | ------: | ----: | ----: | ----: | ----: | ----: | -----: | -----: |
|    1x |       1 |     1 | 0.689 | 0.652 | 1.456 | 1.681 |  7.330 |  0.876 |
|    4x |       1 |     1 | 0.390 | 0.331 | 0.940 | 1.269 |  6.609 |  1.031 |
|    1x |       4 |     1 | 0.877 | 0.856 | 1.739 | 2.016 | 69.772 |  1.198 |
|    1x |       4 |     2 | 1.289 | 1.284 | 2.170 | 2.445 | 70.040 |  1.767 |
|    1x |       4 |     3 | 0.382 | 0.331 | 0.929 | 1.111 | 85.595 |  0.046 |
|    1x |       4 |     4 | 0.343 | 0.273 | 0.891 | 1.250 | 27.346 |  0.273 |
|    4x |       4 |     1 | 0.377 | 0.338 | 0.925 | 1.033 |  6.887 | -0.310 |
|    4x |       4 |     2 | 0.352 | 0.258 | 0.804 | 0.930 |  6.561 | -0.649 |
|    4x |       4 |     3 | 0.331 | 0.294 | 0.773 | 1.004 |  6.874 | -0.454 |
|    4x |       4 |     4 | 0.402 | 0.352 | 0.981 | 1.091 |  6.857 | -0.175 |

## Tsukuba

Total time: 898.52 s at 1x, 224.63 s at 4x. All delays and drift are in ms.

| Speed | Clients | Probe |  Mean |   p50 |   p95 |   p99 |    Max |  Drift |
| ----: | ------: | ----: | ----: | ----: | ----: | ----: | -----: | -----: |
|    1x |       1 |     1 | 0.720 | 0.700 | 1.474 | 1.688 |  6.128 |  1.778 |
|    4x |       1 |     1 | 0.376 | 0.324 | 0.894 | 1.082 |  4.572 | -0.360 |
|    1x |       4 |     1 | 0.546 | 0.475 | 1.300 | 1.587 |  5.227 |  0.700 |
|    1x |       4 |     2 | 0.570 | 0.507 | 1.335 | 1.659 |  2.253 |  0.828 |
|    1x |       4 |     3 | 0.601 | 0.539 | 1.389 | 1.710 | 11.747 |  0.885 |
|    1x |       4 |     4 | 0.579 | 0.507 | 1.377 | 1.717 |  4.269 |  1.440 |
|    4x |       4 |     1 | 0.352 | 0.321 | 0.839 | 0.934 |  1.222 | -0.479 |
|    4x |       4 |     2 | 0.526 | 0.440 | 1.234 | 1.340 |  1.559 |  0.663 |
|    4x |       4 |     3 | 0.376 | 0.317 | 0.875 | 0.944 |  1.316 | -0.242 |
|    4x |       4 |     4 | 0.369 | 0.340 | 0.858 | 1.129 |  1.834 | -0.565 |

## How to read the numbers

Delay is measured relative to the first frame.

| Term  | Meaning                                                                          |
| ----- | -------------------------------------------------------------------------------- |
| p50   | Half of the frames had this delay or less                                        |
| p95   | 95% of the frames had this delay or less                                         |
| p99   | 99% of the frames had this delay or less                                         |
| Max   | The single worst frame                                                           |
| Drift | Delay of the last frame; negative means it was relatively earlier than the first |
