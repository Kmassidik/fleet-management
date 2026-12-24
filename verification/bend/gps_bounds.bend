# Formal verification of GPS Packet Bounds (LilyGO TTGO T-A7670G R2)
# Valid: lat in [-90, 90], lng in [-180, 180], speed in [0, 250]

def valid_gps(lat, lng, speed):
  if lat < -90:
    return 0
  else:
    if lat > 90:
      return 0
    else:
      if lng < -180:
        return 0
      else:
        if lng > 180:
          return 0
        else:
          if speed < 0:
            return 0
          else:
            if speed > 250:
              return 0
            else:
              return 1

def main():
  jkt_ok = valid_gps(-6, 106, 65)
  bad_lat = valid_gps(95, 106, 40)
  bad_lng = valid_gps(-6, 200, 40)
  bad_spd = valid_gps(-6, 106, 300)
  # Expected: (1, 0, 0, 0)
  return (jkt_ok, bad_lat, bad_lng, bad_spd)
