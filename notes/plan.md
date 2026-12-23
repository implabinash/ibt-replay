## `.ibt` files:

- has 5 section one after another
    - main header: 0-111 (112B)
    - disk subheader: 112-143 (32B)
    - channel legend: 144-39_887 (39_744B)
    - session info: 39_888-50_996 (11_079B)
    - samples: 50_997-rest (57_302_078B)

### Channel Legend:

- Channel lagend is a dictionary.
- It holds 276 entries.
- It is more like table headers in a table and values are the samples.

| channel | channel |
| ------- | ------- |
| sample  | sample  |

- each entry in channel is 144B so 276 * 144 = 39_744B
- 27 bools + 55 ints + 5 flags + 186 floats + 5 doubles = 276 channel legends
- All are ground by what they measure:
    - 72 tyres
    - 27 lap info
    - 18 player state
    - 14 session state
    - everything else
