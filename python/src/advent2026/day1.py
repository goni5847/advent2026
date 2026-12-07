from pathlib import Path

dick = dict()

DATA = Path(__file__).resolve().parents[3] / "data" / "id.txt"

with open(DATA, "r") as ids:
    for i in ids:
        i = i.strip()
        if i not in dick:
            dick.setdefault(i,1)
        else:
            value = dick[i]
            dick[i]+=1



sort = sorted(dick.items(), key= lambda x: x[1])

top3 = sort[-3:]

result1 = 1

for i in top3:
    result1 *= int(i[0])

print("TOP3")
print(result1)


bottom3 = sort[:3]

result2 = 1

for i in bottom3:
    result2 *= int(i[0])

print("BOTTOM3")
print(result2)