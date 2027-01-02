import { expect, it } from "vitest";

import {
  AllotUpdateUserPreferencesRequestSchema,
  AllotUserPreferencesSchema,
  GetUserPreferencesResponseSchema,
  UpdateUserPreferencesRequestSchema,
  UplinkUserPreferencesSchema,
  UserPreferencesSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

it("keeps an unset monthly target apart from a set one", () => {
  const unset = fromWireJson(GetUserPreferencesResponseSchema, { preferences: {} });
  expect(unset.preferences?.monthlyTargetUsdMicros).toBeUndefined();

  const body = { monthly_target_usd_micros: "250000000" };
  const update = fromWireJson(AllotUpdateUserPreferencesRequestSchema, body);
  expect(update.monthlyTargetUsdMicros).toBe(250_000_000n);
  expect(toWireJson(AllotUpdateUserPreferencesRequestSchema, update)).toEqual(body);
  expect(toWireJson(AllotUpdateUserPreferencesRequestSchema, fromWireJson(AllotUpdateUserPreferencesRequestSchema, {}))).toEqual({});
});

it("exports the preferences types of Flow, Uplink and Allot under separate names", () => {
  expect(UserPreferencesSchema.typeName).toBe("workfort.flow.v1.UserPreferences");
  expect(UplinkUserPreferencesSchema.typeName).toBe("workfort.uplink.v1.UserPreferences");
  expect(AllotUserPreferencesSchema.typeName).toBe("workfort.allot.v1.UserPreferences");
  expect(UpdateUserPreferencesRequestSchema.typeName).toBe("workfort.uplink.v1.UpdateUserPreferencesRequest");
  expect(AllotUpdateUserPreferencesRequestSchema.typeName).toBe("workfort.allot.v1.UpdateUserPreferencesRequest");
});
