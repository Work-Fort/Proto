// @generated
impl serde::Serialize for AccountReport {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.windows.is_empty() {
            len += 1;
        }
        if !self.generated_at.is_empty() {
            len += 1;
        }
        if self.account.is_some() {
            len += 1;
        }
        if !self.projects.is_empty() {
            len += 1;
        }
        if !self.machines.is_empty() {
            len += 1;
        }
        if self.pool.is_some() {
            len += 1;
        }
        if !self.window_reports.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.AccountReport", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.windows.is_empty() {
            struct_ser.serialize_field("windows", &self.windows)?;
        }
        if !self.generated_at.is_empty() {
            struct_ser.serialize_field("generated_at", &self.generated_at)?;
        }
        if let Some(v) = self.account.as_ref() {
            struct_ser.serialize_field("account", v)?;
        }
        if !self.projects.is_empty() {
            struct_ser.serialize_field("projects", &self.projects)?;
        }
        if !self.machines.is_empty() {
            struct_ser.serialize_field("machines", &self.machines)?;
        }
        if let Some(v) = self.pool.as_ref() {
            struct_ser.serialize_field("pool", v)?;
        }
        if !self.window_reports.is_empty() {
            struct_ser.serialize_field("window_reports", &self.window_reports)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AccountReport {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "windows",
            "generated_at",
            "generatedAt",
            "account",
            "projects",
            "machines",
            "pool",
            "window_reports",
            "windowReports",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Windows,
            GeneratedAt,
            Account,
            Projects,
            Machines,
            Pool,
            WindowReports,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "provider" => Ok(GeneratedField::Provider),
                            "windows" => Ok(GeneratedField::Windows),
                            "generatedAt" | "generated_at" => Ok(GeneratedField::GeneratedAt),
                            "account" => Ok(GeneratedField::Account),
                            "projects" => Ok(GeneratedField::Projects),
                            "machines" => Ok(GeneratedField::Machines),
                            "pool" => Ok(GeneratedField::Pool),
                            "windowReports" | "window_reports" => Ok(GeneratedField::WindowReports),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AccountReport;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.AccountReport")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AccountReport, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut windows__ = None;
                let mut generated_at__ = None;
                let mut account__ = None;
                let mut projects__ = None;
                let mut machines__ = None;
                let mut pool__ = None;
                let mut window_reports__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Windows => {
                            if windows__.is_some() {
                                return Err(serde::de::Error::duplicate_field("windows"));
                            }
                            windows__ = Some(map_.next_value()?);
                        }
                        GeneratedField::GeneratedAt => {
                            if generated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generatedAt"));
                            }
                            generated_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = map_.next_value()?;
                        }
                        GeneratedField::Projects => {
                            if projects__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projects"));
                            }
                            projects__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Machines => {
                            if machines__.is_some() {
                                return Err(serde::de::Error::duplicate_field("machines"));
                            }
                            machines__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pool => {
                            if pool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pool"));
                            }
                            pool__ = map_.next_value()?;
                        }
                        GeneratedField::WindowReports => {
                            if window_reports__.is_some() {
                                return Err(serde::de::Error::duplicate_field("windowReports"));
                            }
                            window_reports__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AccountReport {
                    provider: provider__.unwrap_or_default(),
                    windows: windows__.unwrap_or_default(),
                    generated_at: generated_at__.unwrap_or_default(),
                    account: account__,
                    projects: projects__.unwrap_or_default(),
                    machines: machines__.unwrap_or_default(),
                    pool: pool__,
                    window_reports: window_reports__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.AccountReport", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CandidateWindow {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.window.is_empty() {
            len += 1;
        }
        if self.percent != 0. {
            len += 1;
        }
        if self.resets_at.is_some() {
            len += 1;
        }
        if self.active {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.CandidateWindow", len)?;
        if !self.window.is_empty() {
            struct_ser.serialize_field("window", &self.window)?;
        }
        if self.percent != 0. {
            struct_ser.serialize_field("percent", &self.percent)?;
        }
        if let Some(v) = self.resets_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("resets_at", ToString::to_string(&v).as_str())?;
        }
        if self.active {
            struct_ser.serialize_field("active", &self.active)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CandidateWindow {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "window",
            "percent",
            "resets_at",
            "resetsAt",
            "active",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Window,
            Percent,
            ResetsAt,
            Active,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "window" => Ok(GeneratedField::Window),
                            "percent" => Ok(GeneratedField::Percent),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "active" => Ok(GeneratedField::Active),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CandidateWindow;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.CandidateWindow")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CandidateWindow, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut window__ = None;
                let mut percent__ = None;
                let mut resets_at__ = None;
                let mut active__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Window => {
                            if window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("window"));
                            }
                            window__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Percent => {
                            if percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("percent"));
                            }
                            percent__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Active => {
                            if active__.is_some() {
                                return Err(serde::de::Error::duplicate_field("active"));
                            }
                            active__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CandidateWindow {
                    window: window__.unwrap_or_default(),
                    percent: percent__.unwrap_or_default(),
                    resets_at: resets_at__,
                    active: active__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.CandidateWindow", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CheckBudgetResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.priority.is_empty() {
            len += 1;
        }
        if !self.verdict.is_empty() {
            len += 1;
        }
        if self.allow {
            len += 1;
        }
        if self.fresh {
            len += 1;
        }
        if self.stale {
            len += 1;
        }
        if self.resets_at.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.CheckBudgetResponse", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.priority.is_empty() {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.verdict.is_empty() {
            struct_ser.serialize_field("verdict", &self.verdict)?;
        }
        if self.allow {
            struct_ser.serialize_field("allow", &self.allow)?;
        }
        if self.fresh {
            struct_ser.serialize_field("fresh", &self.fresh)?;
        }
        if self.stale {
            struct_ser.serialize_field("stale", &self.stale)?;
        }
        if let Some(v) = self.resets_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("resets_at", ToString::to_string(&v).as_str())?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CheckBudgetResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "account",
            "project",
            "priority",
            "verdict",
            "allow",
            "fresh",
            "stale",
            "resets_at",
            "resetsAt",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Account,
            Project,
            Priority,
            Verdict,
            Allow,
            Fresh,
            Stale,
            ResetsAt,
            Reason,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "project" => Ok(GeneratedField::Project),
                            "priority" => Ok(GeneratedField::Priority),
                            "verdict" => Ok(GeneratedField::Verdict),
                            "allow" => Ok(GeneratedField::Allow),
                            "fresh" => Ok(GeneratedField::Fresh),
                            "stale" => Ok(GeneratedField::Stale),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "reason" => Ok(GeneratedField::Reason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CheckBudgetResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.CheckBudgetResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CheckBudgetResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut account__ = None;
                let mut project__ = None;
                let mut priority__ = None;
                let mut verdict__ = None;
                let mut allow__ = None;
                let mut fresh__ = None;
                let mut stale__ = None;
                let mut resets_at__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Verdict => {
                            if verdict__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verdict"));
                            }
                            verdict__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Allow => {
                            if allow__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allow"));
                            }
                            allow__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Fresh => {
                            if fresh__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fresh"));
                            }
                            fresh__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Stale => {
                            if stale__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stale"));
                            }
                            stale__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CheckBudgetResponse {
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    verdict: verdict__.unwrap_or_default(),
                    allow: allow__.unwrap_or_default(),
                    fresh: fresh__.unwrap_or_default(),
                    stale: stale__.unwrap_or_default(),
                    resets_at: resets_at__,
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.CheckBudgetResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HubHealthResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.ok {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.HubHealthResponse", len)?;
        if self.ok {
            struct_ser.serialize_field("ok", &self.ok)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HubHealthResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ok",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ok,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "ok" => Ok(GeneratedField::Ok),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HubHealthResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.HubHealthResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HubHealthResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ok__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ok => {
                            if ok__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ok"));
                            }
                            ok__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HubHealthResponse {
                    ok: ok__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.HubHealthResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IngestLimit {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if self.ts != 0 {
            len += 1;
        }
        if self.retry_at != 0 {
            len += 1;
        }
        if self.resets_at != 0 {
            len += 1;
        }
        if !self.session.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if self.attribution.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.IngestLimit", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if self.ts != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("ts", ToString::to_string(&self.ts).as_str())?;
        }
        if self.retry_at != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("retry_at", ToString::to_string(&self.retry_at).as_str())?;
        }
        if self.resets_at != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("resets_at", ToString::to_string(&self.resets_at).as_str())?;
        }
        if !self.session.is_empty() {
            struct_ser.serialize_field("session", &self.session)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if let Some(v) = self.attribution.as_ref() {
            struct_ser.serialize_field("attribution", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IngestLimit {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "account",
            "ts",
            "retry_at",
            "retryAt",
            "resets_at",
            "resetsAt",
            "session",
            "model",
            "code",
            "attribution",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Account,
            Ts,
            RetryAt,
            ResetsAt,
            Session,
            Model,
            Code,
            Attribution,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "ts" => Ok(GeneratedField::Ts),
                            "retryAt" | "retry_at" => Ok(GeneratedField::RetryAt),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "session" => Ok(GeneratedField::Session),
                            "model" => Ok(GeneratedField::Model),
                            "code" => Ok(GeneratedField::Code),
                            "attribution" => Ok(GeneratedField::Attribution),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngestLimit;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.IngestLimit")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IngestLimit, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut account__ = None;
                let mut ts__ = None;
                let mut retry_at__ = None;
                let mut resets_at__ = None;
                let mut session__ = None;
                let mut model__ = None;
                let mut code__ = None;
                let mut attribution__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ts => {
                            if ts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ts"));
                            }
                            ts__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RetryAt => {
                            if retry_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retryAt"));
                            }
                            retry_at__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Session => {
                            if session__.is_some() {
                                return Err(serde::de::Error::duplicate_field("session"));
                            }
                            session__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Attribution => {
                            if attribution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attribution"));
                            }
                            attribution__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IngestLimit {
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    ts: ts__.unwrap_or_default(),
                    retry_at: retry_at__.unwrap_or_default(),
                    resets_at: resets_at__.unwrap_or_default(),
                    session: session__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    attribution: attribution__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.IngestLimit", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IngestMessage {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if self.ts != 0 {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.session.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.family.is_empty() {
            len += 1;
        }
        if self.input != 0 {
            len += 1;
        }
        if self.output != 0 {
            len += 1;
        }
        if self.cw5m != 0 {
            len += 1;
        }
        if self.cw1h != 0 {
            len += 1;
        }
        if self.cr != 0 {
            len += 1;
        }
        if self.attribution.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.IngestMessage", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.ts != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("ts", ToString::to_string(&self.ts).as_str())?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.session.is_empty() {
            struct_ser.serialize_field("session", &self.session)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.family.is_empty() {
            struct_ser.serialize_field("family", &self.family)?;
        }
        if self.input != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("input", ToString::to_string(&self.input).as_str())?;
        }
        if self.output != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("output", ToString::to_string(&self.output).as_str())?;
        }
        if self.cw5m != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cw5m", ToString::to_string(&self.cw5m).as_str())?;
        }
        if self.cw1h != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cw1h", ToString::to_string(&self.cw1h).as_str())?;
        }
        if self.cr != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cr", ToString::to_string(&self.cr).as_str())?;
        }
        if let Some(v) = self.attribution.as_ref() {
            struct_ser.serialize_field("attribution", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IngestMessage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "account",
            "id",
            "ts",
            "project",
            "session",
            "model",
            "family",
            "input",
            "output",
            "cw5m",
            "cw1h",
            "cr",
            "attribution",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Account,
            Id,
            Ts,
            Project,
            Session,
            Model,
            Family,
            Input,
            Output,
            Cw5m,
            Cw1h,
            Cr,
            Attribution,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "id" => Ok(GeneratedField::Id),
                            "ts" => Ok(GeneratedField::Ts),
                            "project" => Ok(GeneratedField::Project),
                            "session" => Ok(GeneratedField::Session),
                            "model" => Ok(GeneratedField::Model),
                            "family" => Ok(GeneratedField::Family),
                            "input" => Ok(GeneratedField::Input),
                            "output" => Ok(GeneratedField::Output),
                            "cw5m" => Ok(GeneratedField::Cw5m),
                            "cw1h" => Ok(GeneratedField::Cw1h),
                            "cr" => Ok(GeneratedField::Cr),
                            "attribution" => Ok(GeneratedField::Attribution),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngestMessage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.IngestMessage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IngestMessage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut account__ = None;
                let mut id__ = None;
                let mut ts__ = None;
                let mut project__ = None;
                let mut session__ = None;
                let mut model__ = None;
                let mut family__ = None;
                let mut input__ = None;
                let mut output__ = None;
                let mut cw5m__ = None;
                let mut cw1h__ = None;
                let mut cr__ = None;
                let mut attribution__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ts => {
                            if ts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ts"));
                            }
                            ts__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Session => {
                            if session__.is_some() {
                                return Err(serde::de::Error::duplicate_field("session"));
                            }
                            session__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Family => {
                            if family__.is_some() {
                                return Err(serde::de::Error::duplicate_field("family"));
                            }
                            family__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Input => {
                            if input__.is_some() {
                                return Err(serde::de::Error::duplicate_field("input"));
                            }
                            input__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Output => {
                            if output__.is_some() {
                                return Err(serde::de::Error::duplicate_field("output"));
                            }
                            output__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Cw5m => {
                            if cw5m__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cw5m"));
                            }
                            cw5m__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Cw1h => {
                            if cw1h__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cw1h"));
                            }
                            cw1h__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Cr => {
                            if cr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cr"));
                            }
                            cr__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Attribution => {
                            if attribution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attribution"));
                            }
                            attribution__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IngestMessage {
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    ts: ts__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    session: session__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    family: family__.unwrap_or_default(),
                    input: input__.unwrap_or_default(),
                    output: output__.unwrap_or_default(),
                    cw5m: cw5m__.unwrap_or_default(),
                    cw1h: cw1h__.unwrap_or_default(),
                    cr: cr__.unwrap_or_default(),
                    attribution: attribution__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.IngestMessage", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IngestReading {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if self.ts != 0 {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.window.is_empty() {
            len += 1;
        }
        if self.percent.is_some() {
            len += 1;
        }
        if self.resets_at != 0 {
            len += 1;
        }
        if !self.session.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.IngestReading", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if self.ts != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("ts", ToString::to_string(&self.ts).as_str())?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.window.is_empty() {
            struct_ser.serialize_field("window", &self.window)?;
        }
        if let Some(v) = self.percent.as_ref() {
            struct_ser.serialize_field("percent", v)?;
        }
        if self.resets_at != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("resets_at", ToString::to_string(&self.resets_at).as_str())?;
        }
        if !self.session.is_empty() {
            struct_ser.serialize_field("session", &self.session)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IngestReading {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "account",
            "ts",
            "source",
            "window",
            "percent",
            "resets_at",
            "resetsAt",
            "session",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Account,
            Ts,
            Source,
            Window,
            Percent,
            ResetsAt,
            Session,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "ts" => Ok(GeneratedField::Ts),
                            "source" => Ok(GeneratedField::Source),
                            "window" => Ok(GeneratedField::Window),
                            "percent" => Ok(GeneratedField::Percent),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "session" => Ok(GeneratedField::Session),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngestReading;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.IngestReading")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IngestReading, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut account__ = None;
                let mut ts__ = None;
                let mut source__ = None;
                let mut window__ = None;
                let mut percent__ = None;
                let mut resets_at__ = None;
                let mut session__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ts => {
                            if ts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ts"));
                            }
                            ts__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Window => {
                            if window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("window"));
                            }
                            window__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Percent => {
                            if percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("percent"));
                            }
                            percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Session => {
                            if session__.is_some() {
                                return Err(serde::de::Error::duplicate_field("session"));
                            }
                            session__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IngestReading {
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    ts: ts__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    window: window__.unwrap_or_default(),
                    percent: percent__,
                    resets_at: resets_at__.unwrap_or_default(),
                    session: session__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.IngestReading", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IngestRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.machine.is_empty() {
            len += 1;
        }
        if !self.messages.is_empty() {
            len += 1;
        }
        if !self.readings.is_empty() {
            len += 1;
        }
        if !self.limits.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.IngestRequest", len)?;
        if !self.machine.is_empty() {
            struct_ser.serialize_field("machine", &self.machine)?;
        }
        if !self.messages.is_empty() {
            struct_ser.serialize_field("messages", &self.messages)?;
        }
        if !self.readings.is_empty() {
            struct_ser.serialize_field("readings", &self.readings)?;
        }
        if !self.limits.is_empty() {
            struct_ser.serialize_field("limits", &self.limits)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IngestRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "machine",
            "messages",
            "readings",
            "limits",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Machine,
            Messages,
            Readings,
            Limits,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "machine" => Ok(GeneratedField::Machine),
                            "messages" => Ok(GeneratedField::Messages),
                            "readings" => Ok(GeneratedField::Readings),
                            "limits" => Ok(GeneratedField::Limits),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngestRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.IngestRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IngestRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut machine__ = None;
                let mut messages__ = None;
                let mut readings__ = None;
                let mut limits__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Machine => {
                            if machine__.is_some() {
                                return Err(serde::de::Error::duplicate_field("machine"));
                            }
                            machine__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Messages => {
                            if messages__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messages"));
                            }
                            messages__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Readings => {
                            if readings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readings"));
                            }
                            readings__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Limits => {
                            if limits__.is_some() {
                                return Err(serde::de::Error::duplicate_field("limits"));
                            }
                            limits__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IngestRequest {
                    machine: machine__.unwrap_or_default(),
                    messages: messages__.unwrap_or_default(),
                    readings: readings__.unwrap_or_default(),
                    limits: limits__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.IngestRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IngestResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.ok {
            len += 1;
        }
        if self.messages != 0 {
            len += 1;
        }
        if self.readings != 0 {
            len += 1;
        }
        if self.limits != 0 {
            len += 1;
        }
        if self.duplicates != 0 {
            len += 1;
        }
        if self.refused != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.IngestResponse", len)?;
        if self.ok {
            struct_ser.serialize_field("ok", &self.ok)?;
        }
        if self.messages != 0 {
            struct_ser.serialize_field("messages", &self.messages)?;
        }
        if self.readings != 0 {
            struct_ser.serialize_field("readings", &self.readings)?;
        }
        if self.limits != 0 {
            struct_ser.serialize_field("limits", &self.limits)?;
        }
        if self.duplicates != 0 {
            struct_ser.serialize_field("duplicates", &self.duplicates)?;
        }
        if self.refused != 0 {
            struct_ser.serialize_field("refused", &self.refused)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IngestResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ok",
            "messages",
            "readings",
            "limits",
            "duplicates",
            "refused",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ok,
            Messages,
            Readings,
            Limits,
            Duplicates,
            Refused,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "ok" => Ok(GeneratedField::Ok),
                            "messages" => Ok(GeneratedField::Messages),
                            "readings" => Ok(GeneratedField::Readings),
                            "limits" => Ok(GeneratedField::Limits),
                            "duplicates" => Ok(GeneratedField::Duplicates),
                            "refused" => Ok(GeneratedField::Refused),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngestResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.IngestResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IngestResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ok__ = None;
                let mut messages__ = None;
                let mut readings__ = None;
                let mut limits__ = None;
                let mut duplicates__ = None;
                let mut refused__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ok => {
                            if ok__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ok"));
                            }
                            ok__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Messages => {
                            if messages__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messages"));
                            }
                            messages__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Readings => {
                            if readings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readings"));
                            }
                            readings__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Limits => {
                            if limits__.is_some() {
                                return Err(serde::de::Error::duplicate_field("limits"));
                            }
                            limits__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Duplicates => {
                            if duplicates__.is_some() {
                                return Err(serde::de::Error::duplicate_field("duplicates"));
                            }
                            duplicates__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Refused => {
                            if refused__.is_some() {
                                return Err(serde::de::Error::duplicate_field("refused"));
                            }
                            refused__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IngestResponse {
                    ok: ok__.unwrap_or_default(),
                    messages: messages__.unwrap_or_default(),
                    readings: readings__.unwrap_or_default(),
                    limits: limits__.unwrap_or_default(),
                    duplicates: duplicates__.unwrap_or_default(),
                    refused: refused__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.IngestResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListPoolsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.at != 0 {
            len += 1;
        }
        if self.fresh_for_seconds != 0 {
            len += 1;
        }
        if self.recommended.is_some() {
            len += 1;
        }
        if !self.pools.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.ListPoolsResponse", len)?;
        if self.at != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("at", ToString::to_string(&self.at).as_str())?;
        }
        if self.fresh_for_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("fresh_for_seconds", ToString::to_string(&self.fresh_for_seconds).as_str())?;
        }
        if let Some(v) = self.recommended.as_ref() {
            struct_ser.serialize_field("recommended", v)?;
        }
        if !self.pools.is_empty() {
            struct_ser.serialize_field("pools", &self.pools)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListPoolsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "at",
            "fresh_for_seconds",
            "freshForSeconds",
            "recommended",
            "pools",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            At,
            FreshForSeconds,
            Recommended,
            Pools,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "at" => Ok(GeneratedField::At),
                            "freshForSeconds" | "fresh_for_seconds" => Ok(GeneratedField::FreshForSeconds),
                            "recommended" => Ok(GeneratedField::Recommended),
                            "pools" => Ok(GeneratedField::Pools),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListPoolsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.ListPoolsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListPoolsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut at__ = None;
                let mut fresh_for_seconds__ = None;
                let mut recommended__ = None;
                let mut pools__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::FreshForSeconds => {
                            if fresh_for_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("freshForSeconds"));
                            }
                            fresh_for_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Recommended => {
                            if recommended__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recommended"));
                            }
                            recommended__ = map_.next_value()?;
                        }
                        GeneratedField::Pools => {
                            if pools__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pools"));
                            }
                            pools__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListPoolsResponse {
                    at: at__.unwrap_or_default(),
                    fresh_for_seconds: fresh_for_seconds__.unwrap_or_default(),
                    recommended: recommended__,
                    pools: pools__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.ListPoolsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProjectWindowUsage {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.percent.is_some() {
            len += 1;
        }
        if self.budget.is_some() {
            len += 1;
        }
        if self.budget_source.is_some() {
            len += 1;
        }
        if self.budget_follows.is_some() {
            len += 1;
        }
        if self.budget_kind.is_some() {
            len += 1;
        }
        if self.reserve.is_some() {
            len += 1;
        }
        if self.reserve_room.is_some() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.tokens.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.ProjectWindowUsage", len)?;
        if let Some(v) = self.percent.as_ref() {
            struct_ser.serialize_field("percent", v)?;
        }
        if let Some(v) = self.budget.as_ref() {
            struct_ser.serialize_field("budget", v)?;
        }
        if let Some(v) = self.budget_source.as_ref() {
            struct_ser.serialize_field("budget_source", v)?;
        }
        if let Some(v) = self.budget_follows.as_ref() {
            struct_ser.serialize_field("budget_follows", v)?;
        }
        if let Some(v) = self.budget_kind.as_ref() {
            struct_ser.serialize_field("budget_kind", v)?;
        }
        if let Some(v) = self.reserve.as_ref() {
            struct_ser.serialize_field("reserve", v)?;
        }
        if let Some(v) = self.reserve_room.as_ref() {
            struct_ser.serialize_field("reserve_room", v)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.tokens.as_ref() {
            struct_ser.serialize_field("tokens", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProjectWindowUsage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "percent",
            "budget",
            "budget_source",
            "budgetSource",
            "budget_follows",
            "budgetFollows",
            "budget_kind",
            "budgetKind",
            "reserve",
            "reserve_room",
            "reserveRoom",
            "state",
            "tokens",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Percent,
            Budget,
            BudgetSource,
            BudgetFollows,
            BudgetKind,
            Reserve,
            ReserveRoom,
            State,
            Tokens,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "percent" => Ok(GeneratedField::Percent),
                            "budget" => Ok(GeneratedField::Budget),
                            "budgetSource" | "budget_source" => Ok(GeneratedField::BudgetSource),
                            "budgetFollows" | "budget_follows" => Ok(GeneratedField::BudgetFollows),
                            "budgetKind" | "budget_kind" => Ok(GeneratedField::BudgetKind),
                            "reserve" => Ok(GeneratedField::Reserve),
                            "reserveRoom" | "reserve_room" => Ok(GeneratedField::ReserveRoom),
                            "state" => Ok(GeneratedField::State),
                            "tokens" => Ok(GeneratedField::Tokens),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProjectWindowUsage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.ProjectWindowUsage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProjectWindowUsage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut percent__ = None;
                let mut budget__ = None;
                let mut budget_source__ = None;
                let mut budget_follows__ = None;
                let mut budget_kind__ = None;
                let mut reserve__ = None;
                let mut reserve_room__ = None;
                let mut state__ = None;
                let mut tokens__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Percent => {
                            if percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("percent"));
                            }
                            percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Budget => {
                            if budget__.is_some() {
                                return Err(serde::de::Error::duplicate_field("budget"));
                            }
                            budget__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::BudgetSource => {
                            if budget_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("budgetSource"));
                            }
                            budget_source__ = map_.next_value()?;
                        }
                        GeneratedField::BudgetFollows => {
                            if budget_follows__.is_some() {
                                return Err(serde::de::Error::duplicate_field("budgetFollows"));
                            }
                            budget_follows__ = map_.next_value()?;
                        }
                        GeneratedField::BudgetKind => {
                            if budget_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("budgetKind"));
                            }
                            budget_kind__ = map_.next_value()?;
                        }
                        GeneratedField::Reserve => {
                            if reserve__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reserve"));
                            }
                            reserve__ = map_.next_value()?;
                        }
                        GeneratedField::ReserveRoom => {
                            if reserve_room__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reserveRoom"));
                            }
                            reserve_room__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tokens => {
                            if tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tokens"));
                            }
                            tokens__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProjectWindowUsage {
                    percent: percent__,
                    budget: budget__,
                    budget_source: budget_source__,
                    budget_follows: budget_follows__,
                    budget_kind: budget_kind__,
                    reserve: reserve__,
                    reserve_room: reserve_room__,
                    state: state__.unwrap_or_default(),
                    tokens: tokens__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.ProjectWindowUsage", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuotaAccount {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.group.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.QuotaAccount", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.group.is_empty() {
            struct_ser.serialize_field("group", &self.group)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for QuotaAccount {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "account",
            "group",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Account,
            Group,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "group" => Ok(GeneratedField::Group),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuotaAccount;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.QuotaAccount")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<QuotaAccount, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut account__ = None;
                let mut group__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Group => {
                            if group__.is_some() {
                                return Err(serde::de::Error::duplicate_field("group"));
                            }
                            group__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(QuotaAccount {
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    group: group__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.QuotaAccount", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuotaError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.ok {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.QuotaError", len)?;
        if self.ok {
            struct_ser.serialize_field("ok", &self.ok)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for QuotaError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ok",
            "error",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ok,
            Error,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "ok" => Ok(GeneratedField::Ok),
                            "error" => Ok(GeneratedField::Error),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuotaError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.QuotaError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<QuotaError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ok__ = None;
                let mut error__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ok => {
                            if ok__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ok"));
                            }
                            ok__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(QuotaError {
                    ok: ok__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.QuotaError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuotaPool {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if self.headroom.is_some() {
            len += 1;
        }
        if !self.tightest.is_empty() {
            len += 1;
        }
        if self.updated_at != 0 {
            len += 1;
        }
        if self.age_seconds != 0 {
            len += 1;
        }
        if self.fresh {
            len += 1;
        }
        if self.stale {
            len += 1;
        }
        if self.limited {
            len += 1;
        }
        if self.limited_at.is_some() {
            len += 1;
        }
        if self.retry_at.is_some() {
            len += 1;
        }
        if !self.windows.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.QuotaPool", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if let Some(v) = self.headroom.as_ref() {
            struct_ser.serialize_field("headroom", v)?;
        }
        if !self.tightest.is_empty() {
            struct_ser.serialize_field("tightest", &self.tightest)?;
        }
        if self.updated_at != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("updated_at", ToString::to_string(&self.updated_at).as_str())?;
        }
        if self.age_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("age_seconds", ToString::to_string(&self.age_seconds).as_str())?;
        }
        if self.fresh {
            struct_ser.serialize_field("fresh", &self.fresh)?;
        }
        if self.stale {
            struct_ser.serialize_field("stale", &self.stale)?;
        }
        if self.limited {
            struct_ser.serialize_field("limited", &self.limited)?;
        }
        if let Some(v) = self.limited_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("limited_at", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.retry_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("retry_at", ToString::to_string(&v).as_str())?;
        }
        if !self.windows.is_empty() {
            struct_ser.serialize_field("windows", &self.windows)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for QuotaPool {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "provider",
            "account",
            "headroom",
            "tightest",
            "updated_at",
            "updatedAt",
            "age_seconds",
            "ageSeconds",
            "fresh",
            "stale",
            "limited",
            "limited_at",
            "limitedAt",
            "retry_at",
            "retryAt",
            "windows",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Provider,
            Account,
            Headroom,
            Tightest,
            UpdatedAt,
            AgeSeconds,
            Fresh,
            Stale,
            Limited,
            LimitedAt,
            RetryAt,
            Windows,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "headroom" => Ok(GeneratedField::Headroom),
                            "tightest" => Ok(GeneratedField::Tightest),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "ageSeconds" | "age_seconds" => Ok(GeneratedField::AgeSeconds),
                            "fresh" => Ok(GeneratedField::Fresh),
                            "stale" => Ok(GeneratedField::Stale),
                            "limited" => Ok(GeneratedField::Limited),
                            "limitedAt" | "limited_at" => Ok(GeneratedField::LimitedAt),
                            "retryAt" | "retry_at" => Ok(GeneratedField::RetryAt),
                            "windows" => Ok(GeneratedField::Windows),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuotaPool;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.QuotaPool")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<QuotaPool, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut provider__ = None;
                let mut account__ = None;
                let mut headroom__ = None;
                let mut tightest__ = None;
                let mut updated_at__ = None;
                let mut age_seconds__ = None;
                let mut fresh__ = None;
                let mut stale__ = None;
                let mut limited__ = None;
                let mut limited_at__ = None;
                let mut retry_at__ = None;
                let mut windows__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Headroom => {
                            if headroom__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headroom"));
                            }
                            headroom__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Tightest => {
                            if tightest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tightest"));
                            }
                            tightest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::AgeSeconds => {
                            if age_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ageSeconds"));
                            }
                            age_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Fresh => {
                            if fresh__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fresh"));
                            }
                            fresh__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Stale => {
                            if stale__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stale"));
                            }
                            stale__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Limited => {
                            if limited__.is_some() {
                                return Err(serde::de::Error::duplicate_field("limited"));
                            }
                            limited__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LimitedAt => {
                            if limited_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("limitedAt"));
                            }
                            limited_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::RetryAt => {
                            if retry_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retryAt"));
                            }
                            retry_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Windows => {
                            if windows__.is_some() {
                                return Err(serde::de::Error::duplicate_field("windows"));
                            }
                            windows__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(QuotaPool {
                    id: id__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    headroom: headroom__,
                    tightest: tightest__.unwrap_or_default(),
                    updated_at: updated_at__.unwrap_or_default(),
                    age_seconds: age_seconds__.unwrap_or_default(),
                    fresh: fresh__.unwrap_or_default(),
                    stale: stale__.unwrap_or_default(),
                    limited: limited__.unwrap_or_default(),
                    limited_at: limited_at__,
                    retry_at: retry_at__,
                    windows: windows__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.QuotaPool", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuotaWindow {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.window.is_empty() {
            len += 1;
        }
        if self.percent.is_some() {
            len += 1;
        }
        if self.resets_at.is_some() {
            len += 1;
        }
        if self.at != 0 {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.short_label.is_empty() {
            len += 1;
        }
        if self.primary {
            len += 1;
        }
        if self.remaining.is_some() {
            len += 1;
        }
        if self.length_seconds.is_some() {
            len += 1;
        }
        if self.active {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        if self.pace_percent.is_some() {
            len += 1;
        }
        if self.pace_delta.is_some() {
            len += 1;
        }
        if !self.pace_status.is_empty() {
            len += 1;
        }
        if self.tokens.is_some() {
            len += 1;
        }
        if self.estimated {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.QuotaWindow", len)?;
        if !self.window.is_empty() {
            struct_ser.serialize_field("window", &self.window)?;
        }
        if let Some(v) = self.percent.as_ref() {
            struct_ser.serialize_field("percent", v)?;
        }
        if let Some(v) = self.resets_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("resets_at", ToString::to_string(&v).as_str())?;
        }
        if self.at != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("at", ToString::to_string(&self.at).as_str())?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.short_label.is_empty() {
            struct_ser.serialize_field("short_label", &self.short_label)?;
        }
        if self.primary {
            struct_ser.serialize_field("primary", &self.primary)?;
        }
        if let Some(v) = self.remaining.as_ref() {
            struct_ser.serialize_field("remaining", v)?;
        }
        if let Some(v) = self.length_seconds.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("length_seconds", ToString::to_string(&v).as_str())?;
        }
        if self.active {
            struct_ser.serialize_field("active", &self.active)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("started_at", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.pace_percent.as_ref() {
            struct_ser.serialize_field("pace_percent", v)?;
        }
        if let Some(v) = self.pace_delta.as_ref() {
            struct_ser.serialize_field("pace_delta", v)?;
        }
        if !self.pace_status.is_empty() {
            struct_ser.serialize_field("pace_status", &self.pace_status)?;
        }
        if let Some(v) = self.tokens.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("tokens", ToString::to_string(&v).as_str())?;
        }
        if self.estimated {
            struct_ser.serialize_field("estimated", &self.estimated)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for QuotaWindow {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "window",
            "percent",
            "resets_at",
            "resetsAt",
            "at",
            "label",
            "short_label",
            "shortLabel",
            "primary",
            "remaining",
            "length_seconds",
            "lengthSeconds",
            "active",
            "started_at",
            "startedAt",
            "pace_percent",
            "pacePercent",
            "pace_delta",
            "paceDelta",
            "pace_status",
            "paceStatus",
            "tokens",
            "estimated",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Window,
            Percent,
            ResetsAt,
            At,
            Label,
            ShortLabel,
            Primary,
            Remaining,
            LengthSeconds,
            Active,
            StartedAt,
            PacePercent,
            PaceDelta,
            PaceStatus,
            Tokens,
            Estimated,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "window" => Ok(GeneratedField::Window),
                            "percent" => Ok(GeneratedField::Percent),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "at" => Ok(GeneratedField::At),
                            "label" => Ok(GeneratedField::Label),
                            "shortLabel" | "short_label" => Ok(GeneratedField::ShortLabel),
                            "primary" => Ok(GeneratedField::Primary),
                            "remaining" => Ok(GeneratedField::Remaining),
                            "lengthSeconds" | "length_seconds" => Ok(GeneratedField::LengthSeconds),
                            "active" => Ok(GeneratedField::Active),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            "pacePercent" | "pace_percent" => Ok(GeneratedField::PacePercent),
                            "paceDelta" | "pace_delta" => Ok(GeneratedField::PaceDelta),
                            "paceStatus" | "pace_status" => Ok(GeneratedField::PaceStatus),
                            "tokens" => Ok(GeneratedField::Tokens),
                            "estimated" => Ok(GeneratedField::Estimated),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuotaWindow;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.QuotaWindow")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<QuotaWindow, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut window__ = None;
                let mut percent__ = None;
                let mut resets_at__ = None;
                let mut at__ = None;
                let mut label__ = None;
                let mut short_label__ = None;
                let mut primary__ = None;
                let mut remaining__ = None;
                let mut length_seconds__ = None;
                let mut active__ = None;
                let mut started_at__ = None;
                let mut pace_percent__ = None;
                let mut pace_delta__ = None;
                let mut pace_status__ = None;
                let mut tokens__ = None;
                let mut estimated__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Window => {
                            if window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("window"));
                            }
                            window__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Percent => {
                            if percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("percent"));
                            }
                            percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ShortLabel => {
                            if short_label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shortLabel"));
                            }
                            short_label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Primary => {
                            if primary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("primary"));
                            }
                            primary__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Remaining => {
                            if remaining__.is_some() {
                                return Err(serde::de::Error::duplicate_field("remaining"));
                            }
                            remaining__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::LengthSeconds => {
                            if length_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lengthSeconds"));
                            }
                            length_seconds__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Active => {
                            if active__.is_some() {
                                return Err(serde::de::Error::duplicate_field("active"));
                            }
                            active__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::PacePercent => {
                            if pace_percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pacePercent"));
                            }
                            pace_percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::PaceDelta => {
                            if pace_delta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("paceDelta"));
                            }
                            pace_delta__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::PaceStatus => {
                            if pace_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("paceStatus"));
                            }
                            pace_status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tokens => {
                            if tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tokens"));
                            }
                            tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Estimated => {
                            if estimated__.is_some() {
                                return Err(serde::de::Error::duplicate_field("estimated"));
                            }
                            estimated__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(QuotaWindow {
                    window: window__.unwrap_or_default(),
                    percent: percent__,
                    resets_at: resets_at__,
                    at: at__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    short_label: short_label__.unwrap_or_default(),
                    primary: primary__.unwrap_or_default(),
                    remaining: remaining__,
                    length_seconds: length_seconds__,
                    active: active__.unwrap_or_default(),
                    started_at: started_at__,
                    pace_percent: pace_percent__,
                    pace_delta: pace_delta__,
                    pace_status: pace_status__.unwrap_or_default(),
                    tokens: tokens__,
                    estimated: estimated__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.QuotaWindow", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RankedCandidate {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.group.is_empty() {
            len += 1;
        }
        if !self.tier.is_empty() {
            len += 1;
        }
        if self.allow {
            len += 1;
        }
        if !self.verdict.is_empty() {
            len += 1;
        }
        if self.fresh {
            len += 1;
        }
        if self.stale {
            len += 1;
        }
        if self.headroom.is_some() {
            len += 1;
        }
        if self.resets_at.is_some() {
            len += 1;
        }
        if !self.windows.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.RankedCandidate", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.group.is_empty() {
            struct_ser.serialize_field("group", &self.group)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        if self.allow {
            struct_ser.serialize_field("allow", &self.allow)?;
        }
        if !self.verdict.is_empty() {
            struct_ser.serialize_field("verdict", &self.verdict)?;
        }
        if self.fresh {
            struct_ser.serialize_field("fresh", &self.fresh)?;
        }
        if self.stale {
            struct_ser.serialize_field("stale", &self.stale)?;
        }
        if let Some(v) = self.headroom.as_ref() {
            struct_ser.serialize_field("headroom", v)?;
        }
        if let Some(v) = self.resets_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("resets_at", ToString::to_string(&v).as_str())?;
        }
        if !self.windows.is_empty() {
            struct_ser.serialize_field("windows", &self.windows)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RankedCandidate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "provider",
            "account",
            "group",
            "tier",
            "allow",
            "verdict",
            "fresh",
            "stale",
            "headroom",
            "resets_at",
            "resetsAt",
            "windows",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Provider,
            Account,
            Group,
            Tier,
            Allow,
            Verdict,
            Fresh,
            Stale,
            Headroom,
            ResetsAt,
            Windows,
            Reason,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "group" => Ok(GeneratedField::Group),
                            "tier" => Ok(GeneratedField::Tier),
                            "allow" => Ok(GeneratedField::Allow),
                            "verdict" => Ok(GeneratedField::Verdict),
                            "fresh" => Ok(GeneratedField::Fresh),
                            "stale" => Ok(GeneratedField::Stale),
                            "headroom" => Ok(GeneratedField::Headroom),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "windows" => Ok(GeneratedField::Windows),
                            "reason" => Ok(GeneratedField::Reason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RankedCandidate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.RankedCandidate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RankedCandidate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut provider__ = None;
                let mut account__ = None;
                let mut group__ = None;
                let mut tier__ = None;
                let mut allow__ = None;
                let mut verdict__ = None;
                let mut fresh__ = None;
                let mut stale__ = None;
                let mut headroom__ = None;
                let mut resets_at__ = None;
                let mut windows__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Group => {
                            if group__.is_some() {
                                return Err(serde::de::Error::duplicate_field("group"));
                            }
                            group__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Allow => {
                            if allow__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allow"));
                            }
                            allow__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Verdict => {
                            if verdict__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verdict"));
                            }
                            verdict__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Fresh => {
                            if fresh__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fresh"));
                            }
                            fresh__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Stale => {
                            if stale__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stale"));
                            }
                            stale__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Headroom => {
                            if headroom__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headroom"));
                            }
                            headroom__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Windows => {
                            if windows__.is_some() {
                                return Err(serde::de::Error::duplicate_field("windows"));
                            }
                            windows__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RankedCandidate {
                    id: id__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    group: group__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                    allow: allow__.unwrap_or_default(),
                    verdict: verdict__.unwrap_or_default(),
                    fresh: fresh__.unwrap_or_default(),
                    stale: stale__.unwrap_or_default(),
                    headroom: headroom__,
                    resets_at: resets_at__,
                    windows: windows__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.RankedCandidate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReportAccount {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.plan.is_empty() {
            len += 1;
        }
        if self.primary {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.ReportAccount", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.plan.is_empty() {
            struct_ser.serialize_field("plan", &self.plan)?;
        }
        if self.primary {
            struct_ser.serialize_field("primary", &self.primary)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReportAccount {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "label",
            "plan",
            "primary",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Label,
            Plan,
            Primary,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "label" => Ok(GeneratedField::Label),
                            "plan" => Ok(GeneratedField::Plan),
                            "primary" => Ok(GeneratedField::Primary),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReportAccount;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.ReportAccount")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReportAccount, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut label__ = None;
                let mut plan__ = None;
                let mut primary__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Plan => {
                            if plan__.is_some() {
                                return Err(serde::de::Error::duplicate_field("plan"));
                            }
                            plan__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Primary => {
                            if primary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("primary"));
                            }
                            primary__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReportAccount {
                    id: id__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    plan: plan__.unwrap_or_default(),
                    primary: primary__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.ReportAccount", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReportMachine {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.last_push.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.ReportMachine", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.last_push.is_empty() {
            struct_ser.serialize_field("last_push", &self.last_push)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReportMachine {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "last_push",
            "lastPush",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            LastPush,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "lastPush" | "last_push" => Ok(GeneratedField::LastPush),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReportMachine;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.ReportMachine")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReportMachine, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut last_push__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastPush => {
                            if last_push__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastPush"));
                            }
                            last_push__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReportMachine {
                    name: name__.unwrap_or_default(),
                    last_push: last_push__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.ReportMachine", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReportProject {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.path.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.renamed {
            len += 1;
        }
        if self.reserve_user {
            len += 1;
        }
        if !self.merged.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.last_active.is_empty() {
            len += 1;
        }
        if !self.by_model.is_empty() {
            len += 1;
        }
        if self.all_time.is_some() {
            len += 1;
        }
        if !self.window_usage.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.ReportProject", len)?;
        if !self.path.is_empty() {
            struct_ser.serialize_field("path", &self.path)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.renamed {
            struct_ser.serialize_field("renamed", &self.renamed)?;
        }
        if self.reserve_user {
            struct_ser.serialize_field("reserve_user", &self.reserve_user)?;
        }
        if !self.merged.is_empty() {
            struct_ser.serialize_field("merged", &self.merged)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.last_active.is_empty() {
            struct_ser.serialize_field("last_active", &self.last_active)?;
        }
        if !self.by_model.is_empty() {
            struct_ser.serialize_field("by_model", &self.by_model)?;
        }
        if let Some(v) = self.all_time.as_ref() {
            struct_ser.serialize_field("all_time", v)?;
        }
        if !self.window_usage.is_empty() {
            struct_ser.serialize_field("window_usage", &self.window_usage)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReportProject {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "path",
            "name",
            "renamed",
            "reserve_user",
            "reserveUser",
            "merged",
            "state",
            "last_active",
            "lastActive",
            "by_model",
            "byModel",
            "all_time",
            "allTime",
            "window_usage",
            "windowUsage",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Path,
            Name,
            Renamed,
            ReserveUser,
            Merged,
            State,
            LastActive,
            ByModel,
            AllTime,
            WindowUsage,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "path" => Ok(GeneratedField::Path),
                            "name" => Ok(GeneratedField::Name),
                            "renamed" => Ok(GeneratedField::Renamed),
                            "reserveUser" | "reserve_user" => Ok(GeneratedField::ReserveUser),
                            "merged" => Ok(GeneratedField::Merged),
                            "state" => Ok(GeneratedField::State),
                            "lastActive" | "last_active" => Ok(GeneratedField::LastActive),
                            "byModel" | "by_model" => Ok(GeneratedField::ByModel),
                            "allTime" | "all_time" => Ok(GeneratedField::AllTime),
                            "windowUsage" | "window_usage" => Ok(GeneratedField::WindowUsage),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReportProject;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.ReportProject")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReportProject, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut path__ = None;
                let mut name__ = None;
                let mut renamed__ = None;
                let mut reserve_user__ = None;
                let mut merged__ = None;
                let mut state__ = None;
                let mut last_active__ = None;
                let mut by_model__ = None;
                let mut all_time__ = None;
                let mut window_usage__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Path => {
                            if path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("path"));
                            }
                            path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Renamed => {
                            if renamed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("renamed"));
                            }
                            renamed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReserveUser => {
                            if reserve_user__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reserveUser"));
                            }
                            reserve_user__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Merged => {
                            if merged__.is_some() {
                                return Err(serde::de::Error::duplicate_field("merged"));
                            }
                            merged__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastActive => {
                            if last_active__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastActive"));
                            }
                            last_active__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ByModel => {
                            if by_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("byModel"));
                            }
                            by_model__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::AllTime => {
                            if all_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allTime"));
                            }
                            all_time__ = map_.next_value()?;
                        }
                        GeneratedField::WindowUsage => {
                            if window_usage__.is_some() {
                                return Err(serde::de::Error::duplicate_field("windowUsage"));
                            }
                            window_usage__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReportProject {
                    path: path__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    renamed: renamed__.unwrap_or_default(),
                    reserve_user: reserve_user__.unwrap_or_default(),
                    merged: merged__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    last_active: last_active__.unwrap_or_default(),
                    by_model: by_model__.unwrap_or_default(),
                    all_time: all_time__,
                    window_usage: window_usage__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.ReportProject", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReportWindow {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.short_label.is_empty() {
            len += 1;
        }
        if !self.budget_name.is_empty() {
            len += 1;
        }
        if self.primary {
            len += 1;
        }
        if self.listed {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.ReportWindow", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.short_label.is_empty() {
            struct_ser.serialize_field("short_label", &self.short_label)?;
        }
        if !self.budget_name.is_empty() {
            struct_ser.serialize_field("budget_name", &self.budget_name)?;
        }
        if self.primary {
            struct_ser.serialize_field("primary", &self.primary)?;
        }
        if self.listed {
            struct_ser.serialize_field("listed", &self.listed)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReportWindow {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "label",
            "short_label",
            "shortLabel",
            "budget_name",
            "budgetName",
            "primary",
            "listed",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Label,
            ShortLabel,
            BudgetName,
            Primary,
            Listed,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "label" => Ok(GeneratedField::Label),
                            "shortLabel" | "short_label" => Ok(GeneratedField::ShortLabel),
                            "budgetName" | "budget_name" => Ok(GeneratedField::BudgetName),
                            "primary" => Ok(GeneratedField::Primary),
                            "listed" => Ok(GeneratedField::Listed),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReportWindow;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.ReportWindow")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReportWindow, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut label__ = None;
                let mut short_label__ = None;
                let mut budget_name__ = None;
                let mut primary__ = None;
                let mut listed__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ShortLabel => {
                            if short_label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shortLabel"));
                            }
                            short_label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BudgetName => {
                            if budget_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("budgetName"));
                            }
                            budget_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Primary => {
                            if primary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("primary"));
                            }
                            primary__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Listed => {
                            if listed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("listed"));
                            }
                            listed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReportWindow {
                    id: id__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    short_label: short_label__.unwrap_or_default(),
                    budget_name: budget_name__.unwrap_or_default(),
                    primary: primary__.unwrap_or_default(),
                    listed: listed__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.ReportWindow", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SelectAccountRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.priority.is_empty() {
            len += 1;
        }
        if !self.strategy.is_empty() {
            len += 1;
        }
        if self.avoid_cold_start.is_some() {
            len += 1;
        }
        if !self.candidates.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.SelectAccountRequest", len)?;
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.priority.is_empty() {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.strategy.is_empty() {
            struct_ser.serialize_field("strategy", &self.strategy)?;
        }
        if let Some(v) = self.avoid_cold_start.as_ref() {
            struct_ser.serialize_field("avoid_cold_start", v)?;
        }
        if !self.candidates.is_empty() {
            struct_ser.serialize_field("candidates", &self.candidates)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SelectAccountRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project",
            "priority",
            "strategy",
            "avoid_cold_start",
            "candidates",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Project,
            Priority,
            Strategy,
            AvoidColdStart,
            Candidates,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "project" => Ok(GeneratedField::Project),
                            "priority" => Ok(GeneratedField::Priority),
                            "strategy" => Ok(GeneratedField::Strategy),
                            "avoid_cold_start" => Ok(GeneratedField::AvoidColdStart),
                            "candidates" => Ok(GeneratedField::Candidates),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SelectAccountRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.SelectAccountRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SelectAccountRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project__ = None;
                let mut priority__ = None;
                let mut strategy__ = None;
                let mut avoid_cold_start__ = None;
                let mut candidates__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Strategy => {
                            if strategy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("strategy"));
                            }
                            strategy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AvoidColdStart => {
                            if avoid_cold_start__.is_some() {
                                return Err(serde::de::Error::duplicate_field("avoid_cold_start"));
                            }
                            avoid_cold_start__ = map_.next_value()?;
                        }
                        GeneratedField::Candidates => {
                            if candidates__.is_some() {
                                return Err(serde::de::Error::duplicate_field("candidates"));
                            }
                            candidates__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SelectAccountRequest {
                    project: project__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    strategy: strategy__.unwrap_or_default(),
                    avoid_cold_start: avoid_cold_start__,
                    candidates: candidates__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.SelectAccountRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SelectAccountResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.allow {
            len += 1;
        }
        if self.selected.is_some() {
            len += 1;
        }
        if !self.verdict.is_empty() {
            len += 1;
        }
        if self.fresh {
            len += 1;
        }
        if self.stale {
            len += 1;
        }
        if self.resets_at.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.ranked.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.SelectAccountResponse", len)?;
        if self.allow {
            struct_ser.serialize_field("allow", &self.allow)?;
        }
        if let Some(v) = self.selected.as_ref() {
            struct_ser.serialize_field("selected", v)?;
        }
        if !self.verdict.is_empty() {
            struct_ser.serialize_field("verdict", &self.verdict)?;
        }
        if self.fresh {
            struct_ser.serialize_field("fresh", &self.fresh)?;
        }
        if self.stale {
            struct_ser.serialize_field("stale", &self.stale)?;
        }
        if let Some(v) = self.resets_at.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("resets_at", ToString::to_string(&v).as_str())?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.ranked.is_empty() {
            struct_ser.serialize_field("ranked", &self.ranked)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SelectAccountResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "allow",
            "selected",
            "verdict",
            "fresh",
            "stale",
            "resets_at",
            "resetsAt",
            "reason",
            "ranked",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Allow,
            Selected,
            Verdict,
            Fresh,
            Stale,
            ResetsAt,
            Reason,
            Ranked,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "allow" => Ok(GeneratedField::Allow),
                            "selected" => Ok(GeneratedField::Selected),
                            "verdict" => Ok(GeneratedField::Verdict),
                            "fresh" => Ok(GeneratedField::Fresh),
                            "stale" => Ok(GeneratedField::Stale),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "reason" => Ok(GeneratedField::Reason),
                            "ranked" => Ok(GeneratedField::Ranked),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SelectAccountResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.SelectAccountResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SelectAccountResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut allow__ = None;
                let mut selected__ = None;
                let mut verdict__ = None;
                let mut fresh__ = None;
                let mut stale__ = None;
                let mut resets_at__ = None;
                let mut reason__ = None;
                let mut ranked__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Allow => {
                            if allow__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allow"));
                            }
                            allow__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Selected => {
                            if selected__.is_some() {
                                return Err(serde::de::Error::duplicate_field("selected"));
                            }
                            selected__ = map_.next_value()?;
                        }
                        GeneratedField::Verdict => {
                            if verdict__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verdict"));
                            }
                            verdict__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Fresh => {
                            if fresh__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fresh"));
                            }
                            fresh__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Stale => {
                            if stale__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stale"));
                            }
                            stale__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ranked => {
                            if ranked__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ranked"));
                            }
                            ranked__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SelectAccountResponse {
                    allow: allow__.unwrap_or_default(),
                    selected: selected__,
                    verdict: verdict__.unwrap_or_default(),
                    fresh: fresh__.unwrap_or_default(),
                    stale: stale__.unwrap_or_default(),
                    resets_at: resets_at__,
                    reason: reason__.unwrap_or_default(),
                    ranked: ranked__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.SelectAccountResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SelectCandidate {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.tier.is_empty() {
            len += 1;
        }
        if self.allot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.SelectCandidate", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        if let Some(v) = self.allot.as_ref() {
            struct_ser.serialize_field("allot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SelectCandidate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "tier",
            "allot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Tier,
            Allot,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "tier" => Ok(GeneratedField::Tier),
                            "allot" => Ok(GeneratedField::Allot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SelectCandidate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.SelectCandidate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SelectCandidate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut tier__ = None;
                let mut allot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Allot => {
                            if allot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allot"));
                            }
                            allot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SelectCandidate {
                    id: id__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                    allot: allot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.SelectCandidate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SelectedCandidate {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.group.is_empty() {
            len += 1;
        }
        if !self.tier.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.SelectedCandidate", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.group.is_empty() {
            struct_ser.serialize_field("group", &self.group)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SelectedCandidate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "provider",
            "account",
            "group",
            "tier",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Provider,
            Account,
            Group,
            Tier,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "group" => Ok(GeneratedField::Group),
                            "tier" => Ok(GeneratedField::Tier),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SelectedCandidate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.SelectedCandidate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SelectedCandidate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut provider__ = None;
                let mut account__ = None;
                let mut group__ = None;
                let mut tier__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Group => {
                            if group__.is_some() {
                                return Err(serde::de::Error::duplicate_field("group"));
                            }
                            group__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SelectedCandidate {
                    id: id__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    group: group__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.SelectedCandidate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TokenTotals {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.input != 0 {
            len += 1;
        }
        if self.output != 0 {
            len += 1;
        }
        if self.cache_write5m != 0 {
            len += 1;
        }
        if self.cache_write1h != 0 {
            len += 1;
        }
        if self.cache_read != 0 {
            len += 1;
        }
        if self.total != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.TokenTotals", len)?;
        if self.input != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("input", ToString::to_string(&self.input).as_str())?;
        }
        if self.output != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("output", ToString::to_string(&self.output).as_str())?;
        }
        if self.cache_write5m != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cache_write5m", ToString::to_string(&self.cache_write5m).as_str())?;
        }
        if self.cache_write1h != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cache_write1h", ToString::to_string(&self.cache_write1h).as_str())?;
        }
        if self.cache_read != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cache_read", ToString::to_string(&self.cache_read).as_str())?;
        }
        if self.total != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("total", ToString::to_string(&self.total).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TokenTotals {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "input",
            "output",
            "cache_write5m",
            "cacheWrite5m",
            "cache_write1h",
            "cacheWrite1h",
            "cache_read",
            "cacheRead",
            "total",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Input,
            Output,
            CacheWrite5m,
            CacheWrite1h,
            CacheRead,
            Total,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "input" => Ok(GeneratedField::Input),
                            "output" => Ok(GeneratedField::Output),
                            "cacheWrite5m" | "cache_write5m" => Ok(GeneratedField::CacheWrite5m),
                            "cacheWrite1h" | "cache_write1h" => Ok(GeneratedField::CacheWrite1h),
                            "cacheRead" | "cache_read" => Ok(GeneratedField::CacheRead),
                            "total" => Ok(GeneratedField::Total),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TokenTotals;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.TokenTotals")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TokenTotals, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut input__ = None;
                let mut output__ = None;
                let mut cache_write5m__ = None;
                let mut cache_write1h__ = None;
                let mut cache_read__ = None;
                let mut total__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Input => {
                            if input__.is_some() {
                                return Err(serde::de::Error::duplicate_field("input"));
                            }
                            input__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Output => {
                            if output__.is_some() {
                                return Err(serde::de::Error::duplicate_field("output"));
                            }
                            output__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CacheWrite5m => {
                            if cache_write5m__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cacheWrite5m"));
                            }
                            cache_write5m__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CacheWrite1h => {
                            if cache_write1h__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cacheWrite1h"));
                            }
                            cache_write1h__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CacheRead => {
                            if cache_read__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cacheRead"));
                            }
                            cache_read__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Total => {
                            if total__.is_some() {
                                return Err(serde::de::Error::duplicate_field("total"));
                            }
                            total__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TokenTotals {
                    input: input__.unwrap_or_default(),
                    output: output__.unwrap_or_default(),
                    cache_write5m: cache_write5m__.unwrap_or_default(),
                    cache_write1h: cache_write1h__.unwrap_or_default(),
                    cache_read: cache_read__.unwrap_or_default(),
                    total: total__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.TokenTotals", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageAccountKey {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageAccountKey", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageAccountKey {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "account",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Account,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageAccountKey;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageAccountKey")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageAccountKey, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut account__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageAccountKey {
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageAccountKey", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageAttribution {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.flow_team_id.is_empty() {
            len += 1;
        }
        if !self.flow_project_id.is_empty() {
            len += 1;
        }
        if !self.flow_instance_id.is_empty() {
            len += 1;
        }
        if !self.flow_work_item_id.is_empty() {
            len += 1;
        }
        if !self.flow_worker_run_id.is_empty() {
            len += 1;
        }
        if !self.turn_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageAttribution", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.flow_team_id.is_empty() {
            struct_ser.serialize_field("flow_team_id", &self.flow_team_id)?;
        }
        if !self.flow_project_id.is_empty() {
            struct_ser.serialize_field("flow_project_id", &self.flow_project_id)?;
        }
        if !self.flow_instance_id.is_empty() {
            struct_ser.serialize_field("flow_instance_id", &self.flow_instance_id)?;
        }
        if !self.flow_work_item_id.is_empty() {
            struct_ser.serialize_field("flow_work_item_id", &self.flow_work_item_id)?;
        }
        if !self.flow_worker_run_id.is_empty() {
            struct_ser.serialize_field("flow_worker_run_id", &self.flow_worker_run_id)?;
        }
        if !self.turn_id.is_empty() {
            struct_ser.serialize_field("turn_id", &self.turn_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageAttribution {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "runtime",
            "flow_team_id",
            "flowTeamId",
            "flow_project_id",
            "flowProjectId",
            "flow_instance_id",
            "flowInstanceId",
            "flow_work_item_id",
            "flowWorkItemId",
            "flow_worker_run_id",
            "flowWorkerRunId",
            "turn_id",
            "turnId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            Runtime,
            FlowTeamId,
            FlowProjectId,
            FlowInstanceId,
            FlowWorkItemId,
            FlowWorkerRunId,
            TurnId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "flowTeamId" | "flow_team_id" => Ok(GeneratedField::FlowTeamId),
                            "flowProjectId" | "flow_project_id" => Ok(GeneratedField::FlowProjectId),
                            "flowInstanceId" | "flow_instance_id" => Ok(GeneratedField::FlowInstanceId),
                            "flowWorkItemId" | "flow_work_item_id" => Ok(GeneratedField::FlowWorkItemId),
                            "flowWorkerRunId" | "flow_worker_run_id" => Ok(GeneratedField::FlowWorkerRunId),
                            "turnId" | "turn_id" => Ok(GeneratedField::TurnId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageAttribution;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageAttribution")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageAttribution, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut runtime__ = None;
                let mut flow_team_id__ = None;
                let mut flow_project_id__ = None;
                let mut flow_instance_id__ = None;
                let mut flow_work_item_id__ = None;
                let mut flow_worker_run_id__ = None;
                let mut turn_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowTeamId => {
                            if flow_team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowTeamId"));
                            }
                            flow_team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowProjectId => {
                            if flow_project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowProjectId"));
                            }
                            flow_project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowInstanceId => {
                            if flow_instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowInstanceId"));
                            }
                            flow_instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowWorkItemId => {
                            if flow_work_item_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowWorkItemId"));
                            }
                            flow_work_item_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowWorkerRunId => {
                            if flow_worker_run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowWorkerRunId"));
                            }
                            flow_worker_run_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TurnId => {
                            if turn_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("turnId"));
                            }
                            turn_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageAttribution {
                    agent_id: agent_id__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    flow_team_id: flow_team_id__.unwrap_or_default(),
                    flow_project_id: flow_project_id__.unwrap_or_default(),
                    flow_instance_id: flow_instance_id__.unwrap_or_default(),
                    flow_work_item_id: flow_work_item_id__.unwrap_or_default(),
                    flow_worker_run_id: flow_worker_run_id__.unwrap_or_default(),
                    turn_id: turn_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageAttribution", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageCost {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.micros.is_some() {
            len += 1;
        }
        if !self.currency.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageCost", len)?;
        if let Some(v) = self.micros.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("micros", ToString::to_string(&v).as_str())?;
        }
        if !self.currency.is_empty() {
            struct_ser.serialize_field("currency", &self.currency)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageCost {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "micros",
            "currency",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Micros,
            Currency,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "micros" => Ok(GeneratedField::Micros),
                            "currency" => Ok(GeneratedField::Currency),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageCost;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageCost")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageCost, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut micros__ = None;
                let mut currency__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Micros => {
                            if micros__.is_some() {
                                return Err(serde::de::Error::duplicate_field("micros"));
                            }
                            micros__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Currency => {
                            if currency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currency"));
                            }
                            currency__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageCost {
                    micros: micros__,
                    currency: currency__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageCost", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageFreshness {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "USAGE_FRESHNESS_UNSPECIFIED",
            Self::Unknown => "USAGE_FRESHNESS_UNKNOWN",
            Self::Fresh => "USAGE_FRESHNESS_FRESH",
            Self::Stale => "USAGE_FRESHNESS_STALE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for UsageFreshness {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "USAGE_FRESHNESS_UNSPECIFIED",
            "USAGE_FRESHNESS_UNKNOWN",
            "USAGE_FRESHNESS_FRESH",
            "USAGE_FRESHNESS_STALE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageFreshness;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "USAGE_FRESHNESS_UNSPECIFIED" => Ok(UsageFreshness::Unspecified),
                    "USAGE_FRESHNESS_UNKNOWN" => Ok(UsageFreshness::Unknown),
                    "USAGE_FRESHNESS_FRESH" => Ok(UsageFreshness::Fresh),
                    "USAGE_FRESHNESS_STALE" => Ok(UsageFreshness::Stale),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for UsageGroupBy {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "USAGE_GROUP_BY_UNSPECIFIED",
            Self::FlowTeamId => "USAGE_GROUP_BY_FLOW_TEAM_ID",
            Self::FlowProjectId => "USAGE_GROUP_BY_FLOW_PROJECT_ID",
            Self::FlowInstanceId => "USAGE_GROUP_BY_FLOW_INSTANCE_ID",
            Self::FlowWorkItemId => "USAGE_GROUP_BY_FLOW_WORK_ITEM_ID",
            Self::FlowWorkerRunId => "USAGE_GROUP_BY_FLOW_WORKER_RUN_ID",
            Self::AgentId => "USAGE_GROUP_BY_AGENT_ID",
            Self::Runtime => "USAGE_GROUP_BY_RUNTIME",
            Self::Provider => "USAGE_GROUP_BY_PROVIDER",
            Self::Account => "USAGE_GROUP_BY_ACCOUNT",
            Self::Model => "USAGE_GROUP_BY_MODEL",
            Self::Hour => "USAGE_GROUP_BY_HOUR",
            Self::Day => "USAGE_GROUP_BY_DAY",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for UsageGroupBy {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "USAGE_GROUP_BY_UNSPECIFIED",
            "USAGE_GROUP_BY_FLOW_TEAM_ID",
            "USAGE_GROUP_BY_FLOW_PROJECT_ID",
            "USAGE_GROUP_BY_FLOW_INSTANCE_ID",
            "USAGE_GROUP_BY_FLOW_WORK_ITEM_ID",
            "USAGE_GROUP_BY_FLOW_WORKER_RUN_ID",
            "USAGE_GROUP_BY_AGENT_ID",
            "USAGE_GROUP_BY_RUNTIME",
            "USAGE_GROUP_BY_PROVIDER",
            "USAGE_GROUP_BY_ACCOUNT",
            "USAGE_GROUP_BY_MODEL",
            "USAGE_GROUP_BY_HOUR",
            "USAGE_GROUP_BY_DAY",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageGroupBy;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "USAGE_GROUP_BY_UNSPECIFIED" => Ok(UsageGroupBy::Unspecified),
                    "USAGE_GROUP_BY_FLOW_TEAM_ID" => Ok(UsageGroupBy::FlowTeamId),
                    "USAGE_GROUP_BY_FLOW_PROJECT_ID" => Ok(UsageGroupBy::FlowProjectId),
                    "USAGE_GROUP_BY_FLOW_INSTANCE_ID" => Ok(UsageGroupBy::FlowInstanceId),
                    "USAGE_GROUP_BY_FLOW_WORK_ITEM_ID" => Ok(UsageGroupBy::FlowWorkItemId),
                    "USAGE_GROUP_BY_FLOW_WORKER_RUN_ID" => Ok(UsageGroupBy::FlowWorkerRunId),
                    "USAGE_GROUP_BY_AGENT_ID" => Ok(UsageGroupBy::AgentId),
                    "USAGE_GROUP_BY_RUNTIME" => Ok(UsageGroupBy::Runtime),
                    "USAGE_GROUP_BY_PROVIDER" => Ok(UsageGroupBy::Provider),
                    "USAGE_GROUP_BY_ACCOUNT" => Ok(UsageGroupBy::Account),
                    "USAGE_GROUP_BY_MODEL" => Ok(UsageGroupBy::Model),
                    "USAGE_GROUP_BY_HOUR" => Ok(UsageGroupBy::Hour),
                    "USAGE_GROUP_BY_DAY" => Ok(UsageGroupBy::Day),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for UsageMetrics {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.input.is_some() {
            len += 1;
        }
        if self.cached_input.is_some() {
            len += 1;
        }
        if self.cache_write_5m.is_some() {
            len += 1;
        }
        if self.cache_write_1h.is_some() {
            len += 1;
        }
        if self.output.is_some() {
            len += 1;
        }
        if self.reasoning.is_some() {
            len += 1;
        }
        if self.total.is_some() {
            len += 1;
        }
        if self.response_count.is_some() {
            len += 1;
        }
        if self.turn_count.is_some() {
            len += 1;
        }
        if self.error_turn_count.is_some() {
            len += 1;
        }
        if !self.costs.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageMetrics", len)?;
        if let Some(v) = self.input.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("input", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.cached_input.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cached_input", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.cache_write_5m.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cache_write_5m", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.cache_write_1h.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("cache_write_1h", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.output.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("output", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.reasoning.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("reasoning", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.total.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("total", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.response_count.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("response_count", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.turn_count.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("turn_count", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.error_turn_count.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("error_turn_count", ToString::to_string(&v).as_str())?;
        }
        if !self.costs.is_empty() {
            struct_ser.serialize_field("costs", &self.costs)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageMetrics {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "input",
            "cached_input",
            "cachedInput",
            "cache_write_5m",
            "cacheWrite5m",
            "cache_write_1h",
            "cacheWrite1h",
            "output",
            "reasoning",
            "total",
            "response_count",
            "responseCount",
            "turn_count",
            "turnCount",
            "error_turn_count",
            "errorTurnCount",
            "costs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Input,
            CachedInput,
            CacheWrite5m,
            CacheWrite1h,
            Output,
            Reasoning,
            Total,
            ResponseCount,
            TurnCount,
            ErrorTurnCount,
            Costs,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "input" => Ok(GeneratedField::Input),
                            "cachedInput" | "cached_input" => Ok(GeneratedField::CachedInput),
                            "cacheWrite5m" | "cache_write_5m" => Ok(GeneratedField::CacheWrite5m),
                            "cacheWrite1h" | "cache_write_1h" => Ok(GeneratedField::CacheWrite1h),
                            "output" => Ok(GeneratedField::Output),
                            "reasoning" => Ok(GeneratedField::Reasoning),
                            "total" => Ok(GeneratedField::Total),
                            "responseCount" | "response_count" => Ok(GeneratedField::ResponseCount),
                            "turnCount" | "turn_count" => Ok(GeneratedField::TurnCount),
                            "errorTurnCount" | "error_turn_count" => Ok(GeneratedField::ErrorTurnCount),
                            "costs" => Ok(GeneratedField::Costs),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageMetrics;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageMetrics")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageMetrics, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut input__ = None;
                let mut cached_input__ = None;
                let mut cache_write_5m__ = None;
                let mut cache_write_1h__ = None;
                let mut output__ = None;
                let mut reasoning__ = None;
                let mut total__ = None;
                let mut response_count__ = None;
                let mut turn_count__ = None;
                let mut error_turn_count__ = None;
                let mut costs__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Input => {
                            if input__.is_some() {
                                return Err(serde::de::Error::duplicate_field("input"));
                            }
                            input__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::CachedInput => {
                            if cached_input__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cachedInput"));
                            }
                            cached_input__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::CacheWrite5m => {
                            if cache_write_5m__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cacheWrite5m"));
                            }
                            cache_write_5m__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::CacheWrite1h => {
                            if cache_write_1h__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cacheWrite1h"));
                            }
                            cache_write_1h__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Output => {
                            if output__.is_some() {
                                return Err(serde::de::Error::duplicate_field("output"));
                            }
                            output__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Reasoning => {
                            if reasoning__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reasoning"));
                            }
                            reasoning__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Total => {
                            if total__.is_some() {
                                return Err(serde::de::Error::duplicate_field("total"));
                            }
                            total__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ResponseCount => {
                            if response_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("responseCount"));
                            }
                            response_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::TurnCount => {
                            if turn_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("turnCount"));
                            }
                            turn_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ErrorTurnCount => {
                            if error_turn_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("errorTurnCount"));
                            }
                            error_turn_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Costs => {
                            if costs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("costs"));
                            }
                            costs__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageMetrics {
                    input: input__,
                    cached_input: cached_input__,
                    cache_write_5m: cache_write_5m__,
                    cache_write_1h: cache_write_1h__,
                    output: output__,
                    reasoning: reasoning__,
                    total: total__,
                    response_count: response_count__,
                    turn_count: turn_count__,
                    error_turn_count: error_turn_count__,
                    costs: costs__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageMetrics", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageReportKey {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.value.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageReportKey", len)?;
        if let Some(v) = self.value.as_ref() {
            match v {
                usage_report_key::Value::FlowTeamId(v) => {
                    struct_ser.serialize_field("flow_team_id", v)?;
                }
                usage_report_key::Value::FlowProjectId(v) => {
                    struct_ser.serialize_field("flow_project_id", v)?;
                }
                usage_report_key::Value::FlowInstanceId(v) => {
                    struct_ser.serialize_field("flow_instance_id", v)?;
                }
                usage_report_key::Value::FlowWorkItemId(v) => {
                    struct_ser.serialize_field("flow_work_item_id", v)?;
                }
                usage_report_key::Value::FlowWorkerRunId(v) => {
                    struct_ser.serialize_field("flow_worker_run_id", v)?;
                }
                usage_report_key::Value::AgentId(v) => {
                    struct_ser.serialize_field("agent_id", v)?;
                }
                usage_report_key::Value::Runtime(v) => {
                    struct_ser.serialize_field("runtime", v)?;
                }
                usage_report_key::Value::Provider(v) => {
                    struct_ser.serialize_field("provider", v)?;
                }
                usage_report_key::Value::Account(v) => {
                    struct_ser.serialize_field("account", v)?;
                }
                usage_report_key::Value::Model(v) => {
                    struct_ser.serialize_field("model", v)?;
                }
                usage_report_key::Value::HourStart(v) => {
                    struct_ser.serialize_field("hour_start", v)?;
                }
                usage_report_key::Value::DayStart(v) => {
                    struct_ser.serialize_field("day_start", v)?;
                }
                usage_report_key::Value::Unattributed(v) => {
                    struct_ser.serialize_field("unattributed", v)?;
                }
            }
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageReportKey {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "flow_team_id",
            "flowTeamId",
            "flow_project_id",
            "flowProjectId",
            "flow_instance_id",
            "flowInstanceId",
            "flow_work_item_id",
            "flowWorkItemId",
            "flow_worker_run_id",
            "flowWorkerRunId",
            "agent_id",
            "agentId",
            "runtime",
            "provider",
            "account",
            "model",
            "hour_start",
            "hourStart",
            "day_start",
            "dayStart",
            "unattributed",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FlowTeamId,
            FlowProjectId,
            FlowInstanceId,
            FlowWorkItemId,
            FlowWorkerRunId,
            AgentId,
            Runtime,
            Provider,
            Account,
            Model,
            HourStart,
            DayStart,
            Unattributed,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "flowTeamId" | "flow_team_id" => Ok(GeneratedField::FlowTeamId),
                            "flowProjectId" | "flow_project_id" => Ok(GeneratedField::FlowProjectId),
                            "flowInstanceId" | "flow_instance_id" => Ok(GeneratedField::FlowInstanceId),
                            "flowWorkItemId" | "flow_work_item_id" => Ok(GeneratedField::FlowWorkItemId),
                            "flowWorkerRunId" | "flow_worker_run_id" => Ok(GeneratedField::FlowWorkerRunId),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "hourStart" | "hour_start" => Ok(GeneratedField::HourStart),
                            "dayStart" | "day_start" => Ok(GeneratedField::DayStart),
                            "unattributed" => Ok(GeneratedField::Unattributed),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageReportKey;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageReportKey")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageReportKey, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut value__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FlowTeamId => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowTeamId"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::FlowTeamId);
                        }
                        GeneratedField::FlowProjectId => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowProjectId"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::FlowProjectId);
                        }
                        GeneratedField::FlowInstanceId => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowInstanceId"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::FlowInstanceId);
                        }
                        GeneratedField::FlowWorkItemId => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowWorkItemId"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::FlowWorkItemId);
                        }
                        GeneratedField::FlowWorkerRunId => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowWorkerRunId"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::FlowWorkerRunId);
                        }
                        GeneratedField::AgentId => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::AgentId);
                        }
                        GeneratedField::Runtime => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::Runtime);
                        }
                        GeneratedField::Provider => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::Provider);
                        }
                        GeneratedField::Account => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::Account)
;
                        }
                        GeneratedField::Model => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::Model);
                        }
                        GeneratedField::HourStart => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hourStart"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::HourStart)
;
                        }
                        GeneratedField::DayStart => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dayStart"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::DayStart)
;
                        }
                        GeneratedField::Unattributed => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unattributed"));
                            }
                            value__ = map_.next_value::<::std::option::Option<_>>()?.map(usage_report_key::Value::Unattributed);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageReportKey {
                    value: value__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageReportKey", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageReportRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.start.is_some() {
            len += 1;
        }
        if self.end.is_some() {
            len += 1;
        }
        if self.group_by != 0 {
            len += 1;
        }
        if !self.flow_team_id.is_empty() {
            len += 1;
        }
        if !self.flow_project_id.is_empty() {
            len += 1;
        }
        if !self.flow_instance_id.is_empty() {
            len += 1;
        }
        if !self.flow_work_item_id.is_empty() {
            len += 1;
        }
        if !self.flow_worker_run_id.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if self.page_size != 0 {
            len += 1;
        }
        if !self.page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageReportRequest", len)?;
        if let Some(v) = self.start.as_ref() {
            struct_ser.serialize_field("start", v)?;
        }
        if let Some(v) = self.end.as_ref() {
            struct_ser.serialize_field("end", v)?;
        }
        if self.group_by != 0 {
            let v = UsageGroupBy::try_from(self.group_by)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.group_by)))?;
            struct_ser.serialize_field("group_by", &v)?;
        }
        if !self.flow_team_id.is_empty() {
            struct_ser.serialize_field("flow_team_id", &self.flow_team_id)?;
        }
        if !self.flow_project_id.is_empty() {
            struct_ser.serialize_field("flow_project_id", &self.flow_project_id)?;
        }
        if !self.flow_instance_id.is_empty() {
            struct_ser.serialize_field("flow_instance_id", &self.flow_instance_id)?;
        }
        if !self.flow_work_item_id.is_empty() {
            struct_ser.serialize_field("flow_work_item_id", &self.flow_work_item_id)?;
        }
        if !self.flow_worker_run_id.is_empty() {
            struct_ser.serialize_field("flow_worker_run_id", &self.flow_worker_run_id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if self.page_size != 0 {
            struct_ser.serialize_field("page_size", &self.page_size)?;
        }
        if !self.page_token.is_empty() {
            struct_ser.serialize_field("page_token", &self.page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageReportRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "start",
            "end",
            "group_by",
            "groupBy",
            "flow_team_id",
            "flowTeamId",
            "flow_project_id",
            "flowProjectId",
            "flow_instance_id",
            "flowInstanceId",
            "flow_work_item_id",
            "flowWorkItemId",
            "flow_worker_run_id",
            "flowWorkerRunId",
            "agent_id",
            "agentId",
            "runtime",
            "provider",
            "account",
            "model",
            "page_size",
            "pageSize",
            "page_token",
            "pageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Start,
            End,
            GroupBy,
            FlowTeamId,
            FlowProjectId,
            FlowInstanceId,
            FlowWorkItemId,
            FlowWorkerRunId,
            AgentId,
            Runtime,
            Provider,
            Account,
            Model,
            PageSize,
            PageToken,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "start" => Ok(GeneratedField::Start),
                            "end" => Ok(GeneratedField::End),
                            "groupBy" | "group_by" => Ok(GeneratedField::GroupBy),
                            "flowTeamId" | "flow_team_id" => Ok(GeneratedField::FlowTeamId),
                            "flowProjectId" | "flow_project_id" => Ok(GeneratedField::FlowProjectId),
                            "flowInstanceId" | "flow_instance_id" => Ok(GeneratedField::FlowInstanceId),
                            "flowWorkItemId" | "flow_work_item_id" => Ok(GeneratedField::FlowWorkItemId),
                            "flowWorkerRunId" | "flow_worker_run_id" => Ok(GeneratedField::FlowWorkerRunId),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "pageSize" | "page_size" => Ok(GeneratedField::PageSize),
                            "pageToken" | "page_token" => Ok(GeneratedField::PageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageReportRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageReportRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageReportRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut start__ = None;
                let mut end__ = None;
                let mut group_by__ = None;
                let mut flow_team_id__ = None;
                let mut flow_project_id__ = None;
                let mut flow_instance_id__ = None;
                let mut flow_work_item_id__ = None;
                let mut flow_worker_run_id__ = None;
                let mut agent_id__ = None;
                let mut runtime__ = None;
                let mut provider__ = None;
                let mut account__ = None;
                let mut model__ = None;
                let mut page_size__ = None;
                let mut page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Start => {
                            if start__.is_some() {
                                return Err(serde::de::Error::duplicate_field("start"));
                            }
                            start__ = map_.next_value()?;
                        }
                        GeneratedField::End => {
                            if end__.is_some() {
                                return Err(serde::de::Error::duplicate_field("end"));
                            }
                            end__ = map_.next_value()?;
                        }
                        GeneratedField::GroupBy => {
                            if group_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("groupBy"));
                            }
                            group_by__ = Some(map_.next_value::<UsageGroupBy>()? as i32);
                        }
                        GeneratedField::FlowTeamId => {
                            if flow_team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowTeamId"));
                            }
                            flow_team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowProjectId => {
                            if flow_project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowProjectId"));
                            }
                            flow_project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowInstanceId => {
                            if flow_instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowInstanceId"));
                            }
                            flow_instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowWorkItemId => {
                            if flow_work_item_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowWorkItemId"));
                            }
                            flow_work_item_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowWorkerRunId => {
                            if flow_worker_run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowWorkerRunId"));
                            }
                            flow_worker_run_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PageSize => {
                            if page_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageSize"));
                            }
                            page_size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PageToken => {
                            if page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageToken"));
                            }
                            page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageReportRequest {
                    start: start__,
                    end: end__,
                    group_by: group_by__.unwrap_or_default(),
                    flow_team_id: flow_team_id__.unwrap_or_default(),
                    flow_project_id: flow_project_id__.unwrap_or_default(),
                    flow_instance_id: flow_instance_id__.unwrap_or_default(),
                    flow_work_item_id: flow_work_item_id__.unwrap_or_default(),
                    flow_worker_run_id: flow_worker_run_id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    page_size: page_size__.unwrap_or_default(),
                    page_token: page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageReportRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageReportResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.rows.is_empty() {
            len += 1;
        }
        if self.totals.is_some() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        if self.generated_at.is_some() {
            len += 1;
        }
        if self.last_successful_ingest_at.is_some() {
            len += 1;
        }
        if self.freshness != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageReportResponse", len)?;
        if !self.rows.is_empty() {
            struct_ser.serialize_field("rows", &self.rows)?;
        }
        if let Some(v) = self.totals.as_ref() {
            struct_ser.serialize_field("totals", v)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        if let Some(v) = self.generated_at.as_ref() {
            struct_ser.serialize_field("generated_at", v)?;
        }
        if let Some(v) = self.last_successful_ingest_at.as_ref() {
            struct_ser.serialize_field("last_successful_ingest_at", v)?;
        }
        if self.freshness != 0 {
            let v = UsageFreshness::try_from(self.freshness)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.freshness)))?;
            struct_ser.serialize_field("freshness", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageReportResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "rows",
            "totals",
            "next_page_token",
            "nextPageToken",
            "generated_at",
            "generatedAt",
            "last_successful_ingest_at",
            "lastSuccessfulIngestAt",
            "freshness",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Rows,
            Totals,
            NextPageToken,
            GeneratedAt,
            LastSuccessfulIngestAt,
            Freshness,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "rows" => Ok(GeneratedField::Rows),
                            "totals" => Ok(GeneratedField::Totals),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            "generatedAt" | "generated_at" => Ok(GeneratedField::GeneratedAt),
                            "lastSuccessfulIngestAt" | "last_successful_ingest_at" => Ok(GeneratedField::LastSuccessfulIngestAt),
                            "freshness" => Ok(GeneratedField::Freshness),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageReportResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageReportResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageReportResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut rows__ = None;
                let mut totals__ = None;
                let mut next_page_token__ = None;
                let mut generated_at__ = None;
                let mut last_successful_ingest_at__ = None;
                let mut freshness__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Rows => {
                            if rows__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rows"));
                            }
                            rows__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Totals => {
                            if totals__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totals"));
                            }
                            totals__ = map_.next_value()?;
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::GeneratedAt => {
                            if generated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generatedAt"));
                            }
                            generated_at__ = map_.next_value()?;
                        }
                        GeneratedField::LastSuccessfulIngestAt => {
                            if last_successful_ingest_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastSuccessfulIngestAt"));
                            }
                            last_successful_ingest_at__ = map_.next_value()?;
                        }
                        GeneratedField::Freshness => {
                            if freshness__.is_some() {
                                return Err(serde::de::Error::duplicate_field("freshness"));
                            }
                            freshness__ = Some(map_.next_value::<UsageFreshness>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageReportResponse {
                    rows: rows__.unwrap_or_default(),
                    totals: totals__,
                    next_page_token: next_page_token__.unwrap_or_default(),
                    generated_at: generated_at__,
                    last_successful_ingest_at: last_successful_ingest_at__,
                    freshness: freshness__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageReportResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UsageReportRow {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.key.is_some() {
            len += 1;
        }
        if self.metrics.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.UsageReportRow", len)?;
        if let Some(v) = self.key.as_ref() {
            struct_ser.serialize_field("key", v)?;
        }
        if let Some(v) = self.metrics.as_ref() {
            struct_ser.serialize_field("metrics", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UsageReportRow {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "key",
            "metrics",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Key,
            Metrics,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "key" => Ok(GeneratedField::Key),
                            "metrics" => Ok(GeneratedField::Metrics),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UsageReportRow;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.UsageReportRow")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UsageReportRow, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut key__ = None;
                let mut metrics__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = map_.next_value()?;
                        }
                        GeneratedField::Metrics => {
                            if metrics__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metrics"));
                            }
                            metrics__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UsageReportRow {
                    key: key__,
                    metrics: metrics__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.UsageReportRow", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WindowCalibration {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.calibrated {
            len += 1;
        }
        if self.steps != 0 {
            len += 1;
        }
        if self.steps_from_elsewhere != 0 {
            len += 1;
        }
        if self.error != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.WindowCalibration", len)?;
        if self.calibrated {
            struct_ser.serialize_field("calibrated", &self.calibrated)?;
        }
        if self.steps != 0 {
            struct_ser.serialize_field("steps", &self.steps)?;
        }
        if self.steps_from_elsewhere != 0 {
            struct_ser.serialize_field("steps_from_elsewhere", &self.steps_from_elsewhere)?;
        }
        if self.error != 0. {
            struct_ser.serialize_field("error", &self.error)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WindowCalibration {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "calibrated",
            "steps",
            "steps_from_elsewhere",
            "stepsFromElsewhere",
            "error",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Calibrated,
            Steps,
            StepsFromElsewhere,
            Error,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "calibrated" => Ok(GeneratedField::Calibrated),
                            "steps" => Ok(GeneratedField::Steps),
                            "stepsFromElsewhere" | "steps_from_elsewhere" => Ok(GeneratedField::StepsFromElsewhere),
                            "error" => Ok(GeneratedField::Error),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WindowCalibration;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.WindowCalibration")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WindowCalibration, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut calibrated__ = None;
                let mut steps__ = None;
                let mut steps_from_elsewhere__ = None;
                let mut error__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Calibrated => {
                            if calibrated__.is_some() {
                                return Err(serde::de::Error::duplicate_field("calibrated"));
                            }
                            calibrated__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Steps => {
                            if steps__.is_some() {
                                return Err(serde::de::Error::duplicate_field("steps"));
                            }
                            steps__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StepsFromElsewhere => {
                            if steps_from_elsewhere__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepsFromElsewhere"));
                            }
                            steps_from_elsewhere__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WindowCalibration {
                    calibrated: calibrated__.unwrap_or_default(),
                    steps: steps__.unwrap_or_default(),
                    steps_from_elsewhere: steps_from_elsewhere__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.WindowCalibration", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WindowReport {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.known {
            len += 1;
        }
        if self.shown {
            len += 1;
        }
        if self.percent.is_some() {
            len += 1;
        }
        if self.last_reading.is_some() {
            len += 1;
        }
        if !self.last_reading_at.is_empty() {
            len += 1;
        }
        if !self.start.is_empty() {
            len += 1;
        }
        if !self.resets_at.is_empty() {
            len += 1;
        }
        if self.local.is_some() {
            len += 1;
        }
        if self.elsewhere.is_some() {
            len += 1;
        }
        if self.reserve.is_some() {
            len += 1;
        }
        if self.reserve_follows.is_some() {
            len += 1;
        }
        if !self.reserve_state.is_empty() {
            len += 1;
        }
        if self.calibration.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.allot.v1.WindowReport", len)?;
        if self.known {
            struct_ser.serialize_field("known", &self.known)?;
        }
        if self.shown {
            struct_ser.serialize_field("shown", &self.shown)?;
        }
        if let Some(v) = self.percent.as_ref() {
            struct_ser.serialize_field("percent", v)?;
        }
        if let Some(v) = self.last_reading.as_ref() {
            struct_ser.serialize_field("last_reading", v)?;
        }
        if !self.last_reading_at.is_empty() {
            struct_ser.serialize_field("last_reading_at", &self.last_reading_at)?;
        }
        if !self.start.is_empty() {
            struct_ser.serialize_field("start", &self.start)?;
        }
        if !self.resets_at.is_empty() {
            struct_ser.serialize_field("resets_at", &self.resets_at)?;
        }
        if let Some(v) = self.local.as_ref() {
            struct_ser.serialize_field("local", v)?;
        }
        if let Some(v) = self.elsewhere.as_ref() {
            struct_ser.serialize_field("elsewhere", v)?;
        }
        if let Some(v) = self.reserve.as_ref() {
            struct_ser.serialize_field("reserve", v)?;
        }
        if let Some(v) = self.reserve_follows.as_ref() {
            struct_ser.serialize_field("reserve_follows", v)?;
        }
        if !self.reserve_state.is_empty() {
            struct_ser.serialize_field("reserve_state", &self.reserve_state)?;
        }
        if let Some(v) = self.calibration.as_ref() {
            struct_ser.serialize_field("calibration", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WindowReport {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "known",
            "shown",
            "percent",
            "last_reading",
            "lastReading",
            "last_reading_at",
            "lastReadingAt",
            "start",
            "resets_at",
            "resetsAt",
            "local",
            "elsewhere",
            "reserve",
            "reserve_follows",
            "reserveFollows",
            "reserve_state",
            "reserveState",
            "calibration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Known,
            Shown,
            Percent,
            LastReading,
            LastReadingAt,
            Start,
            ResetsAt,
            Local,
            Elsewhere,
            Reserve,
            ReserveFollows,
            ReserveState,
            Calibration,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "known" => Ok(GeneratedField::Known),
                            "shown" => Ok(GeneratedField::Shown),
                            "percent" => Ok(GeneratedField::Percent),
                            "lastReading" | "last_reading" => Ok(GeneratedField::LastReading),
                            "lastReadingAt" | "last_reading_at" => Ok(GeneratedField::LastReadingAt),
                            "start" => Ok(GeneratedField::Start),
                            "resetsAt" | "resets_at" => Ok(GeneratedField::ResetsAt),
                            "local" => Ok(GeneratedField::Local),
                            "elsewhere" => Ok(GeneratedField::Elsewhere),
                            "reserve" => Ok(GeneratedField::Reserve),
                            "reserveFollows" | "reserve_follows" => Ok(GeneratedField::ReserveFollows),
                            "reserveState" | "reserve_state" => Ok(GeneratedField::ReserveState),
                            "calibration" => Ok(GeneratedField::Calibration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WindowReport;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.allot.v1.WindowReport")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WindowReport, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut known__ = None;
                let mut shown__ = None;
                let mut percent__ = None;
                let mut last_reading__ = None;
                let mut last_reading_at__ = None;
                let mut start__ = None;
                let mut resets_at__ = None;
                let mut local__ = None;
                let mut elsewhere__ = None;
                let mut reserve__ = None;
                let mut reserve_follows__ = None;
                let mut reserve_state__ = None;
                let mut calibration__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Known => {
                            if known__.is_some() {
                                return Err(serde::de::Error::duplicate_field("known"));
                            }
                            known__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Shown => {
                            if shown__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shown"));
                            }
                            shown__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Percent => {
                            if percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("percent"));
                            }
                            percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::LastReading => {
                            if last_reading__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastReading"));
                            }
                            last_reading__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::LastReadingAt => {
                            if last_reading_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastReadingAt"));
                            }
                            last_reading_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Start => {
                            if start__.is_some() {
                                return Err(serde::de::Error::duplicate_field("start"));
                            }
                            start__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ResetsAt => {
                            if resets_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resetsAt"));
                            }
                            resets_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Local => {
                            if local__.is_some() {
                                return Err(serde::de::Error::duplicate_field("local"));
                            }
                            local__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Elsewhere => {
                            if elsewhere__.is_some() {
                                return Err(serde::de::Error::duplicate_field("elsewhere"));
                            }
                            elsewhere__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Reserve => {
                            if reserve__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reserve"));
                            }
                            reserve__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ReserveFollows => {
                            if reserve_follows__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reserveFollows"));
                            }
                            reserve_follows__ = map_.next_value()?;
                        }
                        GeneratedField::ReserveState => {
                            if reserve_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reserveState"));
                            }
                            reserve_state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Calibration => {
                            if calibration__.is_some() {
                                return Err(serde::de::Error::duplicate_field("calibration"));
                            }
                            calibration__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WindowReport {
                    known: known__.unwrap_or_default(),
                    shown: shown__.unwrap_or_default(),
                    percent: percent__,
                    last_reading: last_reading__,
                    last_reading_at: last_reading_at__.unwrap_or_default(),
                    start: start__.unwrap_or_default(),
                    resets_at: resets_at__.unwrap_or_default(),
                    local: local__,
                    elsewhere: elsewhere__,
                    reserve: reserve__,
                    reserve_follows: reserve_follows__,
                    reserve_state: reserve_state__.unwrap_or_default(),
                    calibration: calibration__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.allot.v1.WindowReport", FIELDS, GeneratedVisitor)
    }
}
