# (x1, y1) = [int(i) for i in input("point 1: ").split(",")]
# (x1_dash, y1_dash) = [int(i) for i in input("point 1 tranformed: ").split(",")]

# (x2, y2) = [int(i) for i in input("point 2: ").split(",")]
# (x2_dash, y2_dash) = [int(i) for i in input("point 2 tranformed: ").split(",")]

# (x3, y3) = [int(i) for i in input("point 3: ").split(",")]
# (x3_dash, y3_dash) = [int(i) for i in input("point 3 tranformed: ").split(",")]

(x1, y1) = (0, 1)
(x1_dash, y1_dash) = (11, 20)

(x2, y2) = (2, 2)
(x2_dash, y2_dash) = (10, 22)

(x3, y3) = (0, 0)
(x3_dash, y3_dash) = (12, 20)

alpha = x1 - x2
beta = x2 - x3
gamma = y1 - y2
delta = y2 - y3
alpha_dash = x1_dash - x2_dash
beta_dash  = x2_dash - x3_dash
gamma_dash = y1_dash - y2_dash
delta_dash  = y2_dash - y3_dash

det = (alpha * delta - beta * gamma)
a = ((alpha_dash * delta) - (beta_dash * gamma)) / det
b = ((alpha * beta_dash) - (alpha_dash * beta)) / det
c = x1_dash - a * x1 - b * y1

d = ((gamma_dash * delta) - (delta_dash * gamma)) / det
e = ((alpha * delta_dash) - (gamma_dash * beta)) / det
f = y1_dash - d * x1 - e * y1

print(f"a = {a}")
print(f"b = {b}")
print(f"c = {c}")

print(f"d = {d}")
print(f"e = {e}")
print(f"f = {f}")

(qx, qy) = (2, 0)

sx = a * qx + b * qy + c
sy = d * qx + e * qy + f

print(f"({qx, qy}) -> ({sx, sy})")