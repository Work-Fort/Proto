// @generated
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
