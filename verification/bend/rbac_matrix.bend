# Formal verification of RBAC Permission Matrix
# Roles: 0 = Admin, 1 = Dispatcher, 2 = Driver

def can_manage_users(role):
  if role == 0:
    return 1
  else:
    return 0

def can_dispatch(role):
  if role == 0:
    return 1
  else:
    if role == 1:
      return 1
    else:
      return 0

def main():
  admin_ok = can_manage_users(0) + can_dispatch(0)
  disp_ok = can_manage_users(1) + can_dispatch(1)
  driver_ok = can_manage_users(2) + can_dispatch(2)
  # Expected: (2, 1, 0)
  return (admin_ok, disp_ok, driver_ok)
