# AHC055

## 考察

## history

v1: 一番ダメージが大きい武器、宝箱を選択(スコア: 420,012, 予測: 419,309)
v2: 素手は耐久力が一番小さい宝箱を選択。v1のバグ修正(スコア: 7,994,778, 予測: 7,986,359)

## command

- 1テストケース実行

```
cargo build
cat .\in\0000.txt | .\target\debug\ahc055.exe > .\out\0000.txt
```

- 一括実行

```
cargo build
python .\simulator.py
```

- tester

```
cargo build --release
cat .\in\0000.txt | .\tools\tester.exe .\target\release\ahc055.exe > .\out\0000.txt
```
