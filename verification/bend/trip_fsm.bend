# Formal verification of Fleet Management Trip Finite-State Machine
# States: 0 = Scheduled, 1 = InProgress, 2 = Completed, 3 = Cancelled

def can_transition(from_s, to_s):
  if from_s == 0:
    if to_s == 1:
      return 1
    else:
      if to_s == 3:
        return 1
      else:
        return 0
  else:
    if from_s == 1:
      if to_s == 2:
        return 1
      else:
        if to_s == 3:
          return 1
        else:
          return 0
    else:
      return 0

# Exhaustive check: sum of valid transitions across all 16 (from, to) pairs must equal 4
# And terminal states (2=Completed, 3=Cancelled) must have 0 outgoing transitions.
def main():
  valid_count = (
    can_transition(0, 0) + can_transition(0, 1) + can_transition(0, 2) + can_transition(0, 3) +
    can_transition(1, 0) + can_transition(1, 1) + can_transition(1, 2) + can_transition(1, 3) +
    can_transition(2, 0) + can_transition(2, 1) + can_transition(2, 2) + can_transition(2, 3) +
    can_transition(3, 0) + can_transition(3, 1) + can_transition(3, 2) + can_transition(3, 3)
  )
  terminal_out = (
    can_transition(2, 0) + can_transition(2, 1) + can_transition(2, 2) + can_transition(2, 3) +
    can_transition(3, 0) + can_transition(3, 1) + can_transition(3, 2) + can_transition(3, 3)
  )
  # Expected: (4, 0)
  return (valid_count, terminal_out)
