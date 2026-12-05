def create_pattern(lines):
    pattern = [c for c in lines[0]]
    for line in lines:
        for i in range(len(line)):
            if pattern[i] == "?" and line[i] != "?" and line[i] != "":
                pattern[i] = line[i]

    return "".join(pattern)

def check_pattern(pattern, code):
    repeats = int(len(code) / len(pattern))
    remainder = int(len(code) % len(pattern))

    print(len(code))
    print(len(pattern))
    print(repeats)
    print(remainder)

    tiled = pattern * repeats + pattern[:remainder]
    print(tiled)
    print(code)

    for (t, c) in zip(tiled, code):
        if c != "?" and c != t and c != "":
            print(f"FAILED:\nPattern: {pattern}\nTiled:   {tiled}\nTarget:  {code}")
            print(f"t:{t} c:{c}")
            print(c != "?")
            print( c != t)
            print( c != "")
            return False

    return True

# pattern = create_pattern(["?vov", "g??"])
# print(pattern)
# result = check_pattern(pattern, "?vovg??")
# print(result)

with open("solution.txt") as file:
    sol = "\n".join(file.readlines())
    sol = sol.split("solution\n")
    #print(sol)

with open("data/inputs/04.txt") as file:
    inputs = file.readlines()

print(sol[1])

for count, (s, i) in enumerate(zip(sol[1:], inputs)):
    ps = [p for p in s.split("\n") if p != '']
    print(ps)
    pattern = create_pattern(ps)
    print(pattern)
    if check_pattern(pattern, i.strip()) is False:
        print(f"bing bing bing on {count}")
        break
    #break