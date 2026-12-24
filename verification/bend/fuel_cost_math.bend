# Formal verification of Fuel Efficiency & Rp/km zero-safe arithmetic

def safe_km_per_liter(dist_km, liters):
  if dist_km <= 0:
    return 0
  else:
    if liters <= 0:
      return 0
    else:
      return dist_km / liters

def safe_rp_per_km(dist_km, cost_rp):
  if dist_km <= 0:
    return 0
  else:
    if cost_rp < 0:
      return 0
    else:
      return cost_rp / dist_km

def main():
  z1 = safe_km_per_liter(0, 50)
  z2 = safe_km_per_liter(200, 0)
  ok1 = safe_km_per_liter(200, 20)
  z3 = safe_rp_per_km(0, 500000)
  ok2 = safe_rp_per_km(200, 200000)
  # Expected: (0, 0, 10, 0, 1000)
  return (z1, z2, ok1, z3, ok2)
