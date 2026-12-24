# Formal verification of STNK / KIR / Insurance / SIM Compliance Classifier
# Levels: 0 = Expired (red), 1 = DueSoon (amber, <= 30 days), 2 = Valid (green, > 30 days)

def classify(days_remaining):
  if days_remaining < 0:
    return 0
  else:
    if days_remaining <= 30:
      return 1
    else:
      return 2

def main():
  c_expired = classify(-1)
  c_today = classify(0)
  c_mid = classify(15)
  c_edge = classify(30)
  c_valid = classify(31)
  # Expected: (0, 1, 1, 1, 2)
  return (c_expired, c_today, c_mid, c_edge, c_valid)
