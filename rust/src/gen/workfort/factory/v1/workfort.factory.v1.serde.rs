// @generated
impl serde::Serialize for CreateImageRepositoryRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.CreateImageRepositoryRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateImageRepositoryRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "name",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            Name,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "name" => Ok(GeneratedField::Name),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateImageRepositoryRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.CreateImageRepositoryRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateImageRepositoryRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateImageRepositoryRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.CreateImageRepositoryRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateNamespaceRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if !self.slug.is_empty() {
            len += 1;
        }
        if self.project_id.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.CreateNamespaceRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if let Some(v) = self.project_id.as_ref() {
            struct_ser.serialize_field("project_id", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateNamespaceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "slug",
            "project_id",
            "projectId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            Slug,
            ProjectId,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "slug" => Ok(GeneratedField::Slug),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateNamespaceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.CreateNamespaceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateNamespaceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut slug__ = None;
                let mut project_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Slug => {
                            if slug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slug"));
                            }
                            slug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateNamespaceRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    project_id: project_id__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.CreateNamespaceRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreatePinRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if !self.pin_name.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if self.kind != 0 {
            len += 1;
        }
        if !self.note.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.CreatePinRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if !self.pin_name.is_empty() {
            struct_ser.serialize_field("pin_name", &self.pin_name)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if self.kind != 0 {
            let v = ImagePinKind::try_from(self.kind)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.kind)))?;
            struct_ser.serialize_field("kind", &v)?;
        }
        if !self.note.is_empty() {
            struct_ser.serialize_field("note", &self.note)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreatePinRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "pin_name",
            "pinName",
            "digest",
            "kind",
            "note",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            PinName,
            Digest,
            Kind,
            Note,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "pinName" | "pin_name" => Ok(GeneratedField::PinName),
                            "digest" => Ok(GeneratedField::Digest),
                            "kind" => Ok(GeneratedField::Kind),
                            "note" => Ok(GeneratedField::Note),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreatePinRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.CreatePinRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreatePinRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut pin_name__ = None;
                let mut digest__ = None;
                let mut kind__ = None;
                let mut note__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PinName => {
                            if pin_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinName"));
                            }
                            pin_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value::<ImagePinKind>()? as i32);
                        }
                        GeneratedField::Note => {
                            if note__.is_some() {
                                return Err(serde::de::Error::duplicate_field("note"));
                            }
                            note__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreatePinRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    pin_name: pin_name__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    note: note__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.CreatePinRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeletePinRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.expected_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.DeletePinRequest", len)?;
        if self.expected_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_revision", ToString::to_string(&self.expected_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeletePinRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "expected_revision",
            "expectedRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ExpectedRevision,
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
                            "expectedRevision" | "expected_revision" => Ok(GeneratedField::ExpectedRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DeletePinRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.DeletePinRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeletePinRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut expected_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ExpectedRevision => {
                            if expected_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedRevision"));
                            }
                            expected_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DeletePinRequest {
                    expected_revision: expected_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.DeletePinRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeletePinResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.image_repo_id.is_empty() {
            len += 1;
        }
        if !self.pin_name.is_empty() {
            len += 1;
        }
        if self.deleted_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.DeletePinResponse", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.image_repo_id.is_empty() {
            struct_ser.serialize_field("image_repo_id", &self.image_repo_id)?;
        }
        if !self.pin_name.is_empty() {
            struct_ser.serialize_field("pin_name", &self.pin_name)?;
        }
        if self.deleted_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("deleted_revision", ToString::to_string(&self.deleted_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeletePinResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "image_repo_id",
            "imageRepoId",
            "pin_name",
            "pinName",
            "deleted_revision",
            "deletedRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            ImageRepoId,
            PinName,
            DeletedRevision,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "imageRepoId" | "image_repo_id" => Ok(GeneratedField::ImageRepoId),
                            "pinName" | "pin_name" => Ok(GeneratedField::PinName),
                            "deletedRevision" | "deleted_revision" => Ok(GeneratedField::DeletedRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DeletePinResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.DeletePinResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeletePinResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut image_repo_id__ = None;
                let mut pin_name__ = None;
                let mut deleted_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ImageRepoId => {
                            if image_repo_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("imageRepoId"));
                            }
                            image_repo_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PinName => {
                            if pin_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinName"));
                            }
                            pin_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeletedRevision => {
                            if deleted_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deletedRevision"));
                            }
                            deleted_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DeletePinResponse {
                    factory_id: factory_id__.unwrap_or_default(),
                    image_repo_id: image_repo_id__.unwrap_or_default(),
                    pin_name: pin_name__.unwrap_or_default(),
                    deleted_revision: deleted_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.DeletePinResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for FactoryError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.code != 0 {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if !self.field.is_empty() {
            len += 1;
        }
        if self.current_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.FactoryError", len)?;
        if self.code != 0 {
            let v = FactoryErrorCode::try_from(self.code)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.code)))?;
            struct_ser.serialize_field("code", &v)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if !self.field.is_empty() {
            struct_ser.serialize_field("field", &self.field)?;
        }
        if self.current_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("current_revision", ToString::to_string(&self.current_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for FactoryError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
            "field",
            "current_revision",
            "currentRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            Field,
            CurrentRevision,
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
                            "code" => Ok(GeneratedField::Code),
                            "message" => Ok(GeneratedField::Message),
                            "field" => Ok(GeneratedField::Field),
                            "currentRevision" | "current_revision" => Ok(GeneratedField::CurrentRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = FactoryError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.FactoryError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<FactoryError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
                let mut field__ = None;
                let mut current_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value::<FactoryErrorCode>()? as i32);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Field => {
                            if field__.is_some() {
                                return Err(serde::de::Error::duplicate_field("field"));
                            }
                            field__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentRevision => {
                            if current_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentRevision"));
                            }
                            current_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(FactoryError {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    field: field__.unwrap_or_default(),
                    current_revision: current_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.FactoryError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for FactoryErrorCode {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "FACTORY_ERROR_CODE_UNSPECIFIED",
            Self::InvalidArgument => "FACTORY_ERROR_CODE_INVALID_ARGUMENT",
            Self::InvalidGcMode => "FACTORY_ERROR_CODE_INVALID_GC_MODE",
            Self::Unauthenticated => "FACTORY_ERROR_CODE_UNAUTHENTICATED",
            Self::PermissionDenied => "FACTORY_ERROR_CODE_PERMISSION_DENIED",
            Self::NamespaceNotFound => "FACTORY_ERROR_CODE_NAMESPACE_NOT_FOUND",
            Self::RepositoryNotFound => "FACTORY_ERROR_CODE_REPOSITORY_NOT_FOUND",
            Self::ManifestNotFound => "FACTORY_ERROR_CODE_MANIFEST_NOT_FOUND",
            Self::PinNotFound => "FACTORY_ERROR_CODE_PIN_NOT_FOUND",
            Self::AlreadyExists => "FACTORY_ERROR_CODE_ALREADY_EXISTS",
            Self::IdempotencyConflict => "FACTORY_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            Self::StaleRevision => "FACTORY_ERROR_CODE_STALE_REVISION",
            Self::ManifestIncomplete => "FACTORY_ERROR_CODE_MANIFEST_INCOMPLETE",
            Self::GcInProgress => "FACTORY_ERROR_CODE_GC_IN_PROGRESS",
            Self::Internal => "FACTORY_ERROR_CODE_INTERNAL",
            Self::Unavailable => "FACTORY_ERROR_CODE_UNAVAILABLE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for FactoryErrorCode {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "FACTORY_ERROR_CODE_UNSPECIFIED",
            "FACTORY_ERROR_CODE_INVALID_ARGUMENT",
            "FACTORY_ERROR_CODE_INVALID_GC_MODE",
            "FACTORY_ERROR_CODE_UNAUTHENTICATED",
            "FACTORY_ERROR_CODE_PERMISSION_DENIED",
            "FACTORY_ERROR_CODE_NAMESPACE_NOT_FOUND",
            "FACTORY_ERROR_CODE_REPOSITORY_NOT_FOUND",
            "FACTORY_ERROR_CODE_MANIFEST_NOT_FOUND",
            "FACTORY_ERROR_CODE_PIN_NOT_FOUND",
            "FACTORY_ERROR_CODE_ALREADY_EXISTS",
            "FACTORY_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            "FACTORY_ERROR_CODE_STALE_REVISION",
            "FACTORY_ERROR_CODE_MANIFEST_INCOMPLETE",
            "FACTORY_ERROR_CODE_GC_IN_PROGRESS",
            "FACTORY_ERROR_CODE_INTERNAL",
            "FACTORY_ERROR_CODE_UNAVAILABLE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = FactoryErrorCode;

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
                    "FACTORY_ERROR_CODE_UNSPECIFIED" => Ok(FactoryErrorCode::Unspecified),
                    "FACTORY_ERROR_CODE_INVALID_ARGUMENT" => Ok(FactoryErrorCode::InvalidArgument),
                    "FACTORY_ERROR_CODE_INVALID_GC_MODE" => Ok(FactoryErrorCode::InvalidGcMode),
                    "FACTORY_ERROR_CODE_UNAUTHENTICATED" => Ok(FactoryErrorCode::Unauthenticated),
                    "FACTORY_ERROR_CODE_PERMISSION_DENIED" => Ok(FactoryErrorCode::PermissionDenied),
                    "FACTORY_ERROR_CODE_NAMESPACE_NOT_FOUND" => Ok(FactoryErrorCode::NamespaceNotFound),
                    "FACTORY_ERROR_CODE_REPOSITORY_NOT_FOUND" => Ok(FactoryErrorCode::RepositoryNotFound),
                    "FACTORY_ERROR_CODE_MANIFEST_NOT_FOUND" => Ok(FactoryErrorCode::ManifestNotFound),
                    "FACTORY_ERROR_CODE_PIN_NOT_FOUND" => Ok(FactoryErrorCode::PinNotFound),
                    "FACTORY_ERROR_CODE_ALREADY_EXISTS" => Ok(FactoryErrorCode::AlreadyExists),
                    "FACTORY_ERROR_CODE_IDEMPOTENCY_CONFLICT" => Ok(FactoryErrorCode::IdempotencyConflict),
                    "FACTORY_ERROR_CODE_STALE_REVISION" => Ok(FactoryErrorCode::StaleRevision),
                    "FACTORY_ERROR_CODE_MANIFEST_INCOMPLETE" => Ok(FactoryErrorCode::ManifestIncomplete),
                    "FACTORY_ERROR_CODE_GC_IN_PROGRESS" => Ok(FactoryErrorCode::GcInProgress),
                    "FACTORY_ERROR_CODE_INTERNAL" => Ok(FactoryErrorCode::Internal),
                    "FACTORY_ERROR_CODE_UNAVAILABLE" => Ok(FactoryErrorCode::Unavailable),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for GcMode {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "GC_MODE_UNSPECIFIED",
            Self::DryRun => "GC_MODE_DRY_RUN",
            Self::Sweep => "GC_MODE_SWEEP",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for GcMode {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "GC_MODE_UNSPECIFIED",
            "GC_MODE_DRY_RUN",
            "GC_MODE_SWEEP",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GcMode;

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
                    "GC_MODE_UNSPECIFIED" => Ok(GcMode::Unspecified),
                    "GC_MODE_DRY_RUN" => Ok(GcMode::DryRun),
                    "GC_MODE_SWEEP" => Ok(GcMode::Sweep),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ImageManifest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.image_repo_id.is_empty() {
            len += 1;
        }
        if !self.namespace_id.is_empty() {
            len += 1;
        }
        if !self.full_name.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if !self.media_type.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if self.pushed_at.is_some() {
            len += 1;
        }
        if !self.pushed_by.is_empty() {
            len += 1;
        }
        if !self.pull_ref.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.platforms.is_empty() {
            len += 1;
        }
        if !self.pins.is_empty() {
            len += 1;
        }
        if self.client_metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ImageManifest", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.image_repo_id.is_empty() {
            struct_ser.serialize_field("image_repo_id", &self.image_repo_id)?;
        }
        if !self.namespace_id.is_empty() {
            struct_ser.serialize_field("namespace_id", &self.namespace_id)?;
        }
        if !self.full_name.is_empty() {
            struct_ser.serialize_field("full_name", &self.full_name)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if !self.media_type.is_empty() {
            struct_ser.serialize_field("media_type", &self.media_type)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if let Some(v) = self.pushed_at.as_ref() {
            struct_ser.serialize_field("pushed_at", v)?;
        }
        if !self.pushed_by.is_empty() {
            struct_ser.serialize_field("pushed_by", &self.pushed_by)?;
        }
        if !self.pull_ref.is_empty() {
            struct_ser.serialize_field("pull_ref", &self.pull_ref)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.platforms.is_empty() {
            struct_ser.serialize_field("platforms", &self.platforms)?;
        }
        if !self.pins.is_empty() {
            struct_ser.serialize_field("pins", &self.pins)?;
        }
        if let Some(v) = self.client_metadata.as_ref() {
            struct_ser.serialize_field("client_metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImageManifest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "image_repo_id",
            "imageRepoId",
            "namespace_id",
            "namespaceId",
            "full_name",
            "fullName",
            "digest",
            "media_type",
            "mediaType",
            "size_bytes",
            "sizeBytes",
            "pushed_at",
            "pushedAt",
            "pushed_by",
            "pushedBy",
            "pull_ref",
            "pullRef",
            "tags",
            "platforms",
            "pins",
            "client_metadata",
            "clientMetadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            ImageRepoId,
            NamespaceId,
            FullName,
            Digest,
            MediaType,
            SizeBytes,
            PushedAt,
            PushedBy,
            PullRef,
            Tags,
            Platforms,
            Pins,
            ClientMetadata,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "imageRepoId" | "image_repo_id" => Ok(GeneratedField::ImageRepoId),
                            "namespaceId" | "namespace_id" => Ok(GeneratedField::NamespaceId),
                            "fullName" | "full_name" => Ok(GeneratedField::FullName),
                            "digest" => Ok(GeneratedField::Digest),
                            "mediaType" | "media_type" => Ok(GeneratedField::MediaType),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "pushedAt" | "pushed_at" => Ok(GeneratedField::PushedAt),
                            "pushedBy" | "pushed_by" => Ok(GeneratedField::PushedBy),
                            "pullRef" | "pull_ref" => Ok(GeneratedField::PullRef),
                            "tags" => Ok(GeneratedField::Tags),
                            "platforms" => Ok(GeneratedField::Platforms),
                            "pins" => Ok(GeneratedField::Pins),
                            "clientMetadata" | "client_metadata" => Ok(GeneratedField::ClientMetadata),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImageManifest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ImageManifest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImageManifest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut image_repo_id__ = None;
                let mut namespace_id__ = None;
                let mut full_name__ = None;
                let mut digest__ = None;
                let mut media_type__ = None;
                let mut size_bytes__ = None;
                let mut pushed_at__ = None;
                let mut pushed_by__ = None;
                let mut pull_ref__ = None;
                let mut tags__ = None;
                let mut platforms__ = None;
                let mut pins__ = None;
                let mut client_metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ImageRepoId => {
                            if image_repo_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("imageRepoId"));
                            }
                            image_repo_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NamespaceId => {
                            if namespace_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("namespaceId"));
                            }
                            namespace_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FullName => {
                            if full_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fullName"));
                            }
                            full_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MediaType => {
                            if media_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mediaType"));
                            }
                            media_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PushedAt => {
                            if pushed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pushedAt"));
                            }
                            pushed_at__ = map_.next_value()?;
                        }
                        GeneratedField::PushedBy => {
                            if pushed_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pushedBy"));
                            }
                            pushed_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PullRef => {
                            if pull_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pullRef"));
                            }
                            pull_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Platforms => {
                            if platforms__.is_some() {
                                return Err(serde::de::Error::duplicate_field("platforms"));
                            }
                            platforms__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pins => {
                            if pins__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pins"));
                            }
                            pins__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ClientMetadata => {
                            if client_metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("clientMetadata"));
                            }
                            client_metadata__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImageManifest {
                    factory_id: factory_id__.unwrap_or_default(),
                    image_repo_id: image_repo_id__.unwrap_or_default(),
                    namespace_id: namespace_id__.unwrap_or_default(),
                    full_name: full_name__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    media_type: media_type__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    pushed_at: pushed_at__,
                    pushed_by: pushed_by__.unwrap_or_default(),
                    pull_ref: pull_ref__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    platforms: platforms__.unwrap_or_default(),
                    pins: pins__.unwrap_or_default(),
                    client_metadata: client_metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ImageManifest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ImagePin {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.namespace_id.is_empty() {
            len += 1;
        }
        if !self.image_repo_id.is_empty() {
            len += 1;
        }
        if !self.pin_name.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if self.kind != 0 {
            len += 1;
        }
        if !self.note.is_empty() {
            len += 1;
        }
        if self.revision != 0 {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if !self.updated_by.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ImagePin", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.namespace_id.is_empty() {
            struct_ser.serialize_field("namespace_id", &self.namespace_id)?;
        }
        if !self.image_repo_id.is_empty() {
            struct_ser.serialize_field("image_repo_id", &self.image_repo_id)?;
        }
        if !self.pin_name.is_empty() {
            struct_ser.serialize_field("pin_name", &self.pin_name)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if self.kind != 0 {
            let v = ImagePinKind::try_from(self.kind)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.kind)))?;
            struct_ser.serialize_field("kind", &v)?;
        }
        if !self.note.is_empty() {
            struct_ser.serialize_field("note", &self.note)?;
        }
        if self.revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("revision", ToString::to_string(&self.revision).as_str())?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if !self.updated_by.is_empty() {
            struct_ser.serialize_field("updated_by", &self.updated_by)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImagePin {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "namespace_id",
            "namespaceId",
            "image_repo_id",
            "imageRepoId",
            "pin_name",
            "pinName",
            "digest",
            "kind",
            "note",
            "revision",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "updated_by",
            "updatedBy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            NamespaceId,
            ImageRepoId,
            PinName,
            Digest,
            Kind,
            Note,
            Revision,
            CreatedAt,
            UpdatedAt,
            UpdatedBy,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "namespaceId" | "namespace_id" => Ok(GeneratedField::NamespaceId),
                            "imageRepoId" | "image_repo_id" => Ok(GeneratedField::ImageRepoId),
                            "pinName" | "pin_name" => Ok(GeneratedField::PinName),
                            "digest" => Ok(GeneratedField::Digest),
                            "kind" => Ok(GeneratedField::Kind),
                            "note" => Ok(GeneratedField::Note),
                            "revision" => Ok(GeneratedField::Revision),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "updatedBy" | "updated_by" => Ok(GeneratedField::UpdatedBy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImagePin;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ImagePin")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImagePin, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut namespace_id__ = None;
                let mut image_repo_id__ = None;
                let mut pin_name__ = None;
                let mut digest__ = None;
                let mut kind__ = None;
                let mut note__ = None;
                let mut revision__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut updated_by__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NamespaceId => {
                            if namespace_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("namespaceId"));
                            }
                            namespace_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ImageRepoId => {
                            if image_repo_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("imageRepoId"));
                            }
                            image_repo_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PinName => {
                            if pin_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinName"));
                            }
                            pin_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value::<ImagePinKind>()? as i32);
                        }
                        GeneratedField::Note => {
                            if note__.is_some() {
                                return Err(serde::de::Error::duplicate_field("note"));
                            }
                            note__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedBy => {
                            if updated_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedBy"));
                            }
                            updated_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImagePin {
                    factory_id: factory_id__.unwrap_or_default(),
                    namespace_id: namespace_id__.unwrap_or_default(),
                    image_repo_id: image_repo_id__.unwrap_or_default(),
                    pin_name: pin_name__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    note: note__.unwrap_or_default(),
                    revision: revision__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    updated_by: updated_by__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ImagePin", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ImagePinKind {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "IMAGE_PIN_KIND_UNSPECIFIED",
            Self::Deployed => "IMAGE_PIN_KIND_DEPLOYED",
            Self::Rollback => "IMAGE_PIN_KIND_ROLLBACK",
            Self::Release => "IMAGE_PIN_KIND_RELEASE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ImagePinKind {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "IMAGE_PIN_KIND_UNSPECIFIED",
            "IMAGE_PIN_KIND_DEPLOYED",
            "IMAGE_PIN_KIND_ROLLBACK",
            "IMAGE_PIN_KIND_RELEASE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImagePinKind;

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
                    "IMAGE_PIN_KIND_UNSPECIFIED" => Ok(ImagePinKind::Unspecified),
                    "IMAGE_PIN_KIND_DEPLOYED" => Ok(ImagePinKind::Deployed),
                    "IMAGE_PIN_KIND_ROLLBACK" => Ok(ImagePinKind::Rollback),
                    "IMAGE_PIN_KIND_RELEASE" => Ok(ImagePinKind::Release),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ImagePlatform {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.digest.is_empty() {
            len += 1;
        }
        if !self.os.is_empty() {
            len += 1;
        }
        if !self.architecture.is_empty() {
            len += 1;
        }
        if !self.variant.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if !self.media_type.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ImagePlatform", len)?;
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if !self.os.is_empty() {
            struct_ser.serialize_field("os", &self.os)?;
        }
        if !self.architecture.is_empty() {
            struct_ser.serialize_field("architecture", &self.architecture)?;
        }
        if !self.variant.is_empty() {
            struct_ser.serialize_field("variant", &self.variant)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if !self.media_type.is_empty() {
            struct_ser.serialize_field("media_type", &self.media_type)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImagePlatform {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "digest",
            "os",
            "architecture",
            "variant",
            "size_bytes",
            "sizeBytes",
            "media_type",
            "mediaType",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Digest,
            Os,
            Architecture,
            Variant,
            SizeBytes,
            MediaType,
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
                            "digest" => Ok(GeneratedField::Digest),
                            "os" => Ok(GeneratedField::Os),
                            "architecture" => Ok(GeneratedField::Architecture),
                            "variant" => Ok(GeneratedField::Variant),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "mediaType" | "media_type" => Ok(GeneratedField::MediaType),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImagePlatform;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ImagePlatform")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImagePlatform, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut digest__ = None;
                let mut os__ = None;
                let mut architecture__ = None;
                let mut variant__ = None;
                let mut size_bytes__ = None;
                let mut media_type__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Os => {
                            if os__.is_some() {
                                return Err(serde::de::Error::duplicate_field("os"));
                            }
                            os__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Architecture => {
                            if architecture__.is_some() {
                                return Err(serde::de::Error::duplicate_field("architecture"));
                            }
                            architecture__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Variant => {
                            if variant__.is_some() {
                                return Err(serde::de::Error::duplicate_field("variant"));
                            }
                            variant__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MediaType => {
                            if media_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mediaType"));
                            }
                            media_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImagePlatform {
                    digest: digest__.unwrap_or_default(),
                    os: os__.unwrap_or_default(),
                    architecture: architecture__.unwrap_or_default(),
                    variant: variant__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    media_type: media_type__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ImagePlatform", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ImageRepository {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.image_repo_id.is_empty() {
            len += 1;
        }
        if !self.namespace_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.full_name.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ImageRepository", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.image_repo_id.is_empty() {
            struct_ser.serialize_field("image_repo_id", &self.image_repo_id)?;
        }
        if !self.namespace_id.is_empty() {
            struct_ser.serialize_field("namespace_id", &self.namespace_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.full_name.is_empty() {
            struct_ser.serialize_field("full_name", &self.full_name)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImageRepository {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "image_repo_id",
            "imageRepoId",
            "namespace_id",
            "namespaceId",
            "name",
            "full_name",
            "fullName",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            ImageRepoId,
            NamespaceId,
            Name,
            FullName,
            CreatedAt,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "imageRepoId" | "image_repo_id" => Ok(GeneratedField::ImageRepoId),
                            "namespaceId" | "namespace_id" => Ok(GeneratedField::NamespaceId),
                            "name" => Ok(GeneratedField::Name),
                            "fullName" | "full_name" => Ok(GeneratedField::FullName),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImageRepository;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ImageRepository")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImageRepository, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut image_repo_id__ = None;
                let mut namespace_id__ = None;
                let mut name__ = None;
                let mut full_name__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ImageRepoId => {
                            if image_repo_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("imageRepoId"));
                            }
                            image_repo_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NamespaceId => {
                            if namespace_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("namespaceId"));
                            }
                            namespace_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FullName => {
                            if full_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fullName"));
                            }
                            full_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImageRepository {
                    factory_id: factory_id__.unwrap_or_default(),
                    image_repo_id: image_repo_id__.unwrap_or_default(),
                    namespace_id: namespace_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    full_name: full_name__.unwrap_or_default(),
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ImageRepository", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ImageTag {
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
        if !self.pull_ref.is_empty() {
            len += 1;
        }
        if self.protected {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if !self.pushed_by.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ImageTag", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.pull_ref.is_empty() {
            struct_ser.serialize_field("pull_ref", &self.pull_ref)?;
        }
        if self.protected {
            struct_ser.serialize_field("protected", &self.protected)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if !self.pushed_by.is_empty() {
            struct_ser.serialize_field("pushed_by", &self.pushed_by)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImageTag {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "pull_ref",
            "pullRef",
            "protected",
            "updated_at",
            "updatedAt",
            "pushed_by",
            "pushedBy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            PullRef,
            Protected,
            UpdatedAt,
            PushedBy,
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
                            "pullRef" | "pull_ref" => Ok(GeneratedField::PullRef),
                            "protected" => Ok(GeneratedField::Protected),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "pushedBy" | "pushed_by" => Ok(GeneratedField::PushedBy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImageTag;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ImageTag")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImageTag, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut pull_ref__ = None;
                let mut protected__ = None;
                let mut updated_at__ = None;
                let mut pushed_by__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PullRef => {
                            if pull_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pullRef"));
                            }
                            pull_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Protected => {
                            if protected__.is_some() {
                                return Err(serde::de::Error::duplicate_field("protected"));
                            }
                            protected__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::PushedBy => {
                            if pushed_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pushedBy"));
                            }
                            pushed_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImageTag {
                    name: name__.unwrap_or_default(),
                    pull_ref: pull_ref__.unwrap_or_default(),
                    protected: protected__.unwrap_or_default(),
                    updated_at: updated_at__,
                    pushed_by: pushed_by__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ImageTag", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListImageRepositoriesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.repositories.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ListImageRepositoriesResponse", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.repositories.is_empty() {
            struct_ser.serialize_field("repositories", &self.repositories)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListImageRepositoriesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "repositories",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            Repositories,
            NextPageToken,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "repositories" => Ok(GeneratedField::Repositories),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListImageRepositoriesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ListImageRepositoriesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListImageRepositoriesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut repositories__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repositories => {
                            if repositories__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repositories"));
                            }
                            repositories__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListImageRepositoriesResponse {
                    factory_id: factory_id__.unwrap_or_default(),
                    repositories: repositories__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ListImageRepositoriesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListImagesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.images.is_empty() {
            len += 1;
        }
        if !self.registry_origin.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ListImagesResponse", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.images.is_empty() {
            struct_ser.serialize_field("images", &self.images)?;
        }
        if !self.registry_origin.is_empty() {
            struct_ser.serialize_field("registry_origin", &self.registry_origin)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListImagesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "images",
            "registry_origin",
            "registryOrigin",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            Images,
            RegistryOrigin,
            NextPageToken,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "images" => Ok(GeneratedField::Images),
                            "registryOrigin" | "registry_origin" => Ok(GeneratedField::RegistryOrigin),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListImagesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ListImagesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListImagesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut images__ = None;
                let mut registry_origin__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Images => {
                            if images__.is_some() {
                                return Err(serde::de::Error::duplicate_field("images"));
                            }
                            images__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RegistryOrigin => {
                            if registry_origin__.is_some() {
                                return Err(serde::de::Error::duplicate_field("registryOrigin"));
                            }
                            registry_origin__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListImagesResponse {
                    factory_id: factory_id__.unwrap_or_default(),
                    images: images__.unwrap_or_default(),
                    registry_origin: registry_origin__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ListImagesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListNamespacesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.namespaces.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ListNamespacesResponse", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.namespaces.is_empty() {
            struct_ser.serialize_field("namespaces", &self.namespaces)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListNamespacesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "namespaces",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            Namespaces,
            NextPageToken,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "namespaces" => Ok(GeneratedField::Namespaces),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListNamespacesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ListNamespacesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListNamespacesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut namespaces__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Namespaces => {
                            if namespaces__.is_some() {
                                return Err(serde::de::Error::duplicate_field("namespaces"));
                            }
                            namespaces__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListNamespacesResponse {
                    factory_id: factory_id__.unwrap_or_default(),
                    namespaces: namespaces__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ListNamespacesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListPinsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.pins.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.ListPinsResponse", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.pins.is_empty() {
            struct_ser.serialize_field("pins", &self.pins)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListPinsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "pins",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            Pins,
            NextPageToken,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "pins" => Ok(GeneratedField::Pins),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListPinsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.ListPinsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListPinsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut pins__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pins => {
                            if pins__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pins"));
                            }
                            pins__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListPinsResponse {
                    factory_id: factory_id__.unwrap_or_default(),
                    pins: pins__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.ListPinsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Namespace {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.namespace_id.is_empty() {
            len += 1;
        }
        if !self.slug.is_empty() {
            len += 1;
        }
        if self.project_id.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.Namespace", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.namespace_id.is_empty() {
            struct_ser.serialize_field("namespace_id", &self.namespace_id)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if let Some(v) = self.project_id.as_ref() {
            struct_ser.serialize_field("project_id", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Namespace {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "namespace_id",
            "namespaceId",
            "slug",
            "project_id",
            "projectId",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            NamespaceId,
            Slug,
            ProjectId,
            CreatedAt,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "namespaceId" | "namespace_id" => Ok(GeneratedField::NamespaceId),
                            "slug" => Ok(GeneratedField::Slug),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Namespace;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.Namespace")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Namespace, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut namespace_id__ = None;
                let mut slug__ = None;
                let mut project_id__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NamespaceId => {
                            if namespace_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("namespaceId"));
                            }
                            namespace_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Slug => {
                            if slug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slug"));
                            }
                            slug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Namespace {
                    factory_id: factory_id__.unwrap_or_default(),
                    namespace_id: namespace_id__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    project_id: project_id__,
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.Namespace", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RunGcRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.mode != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.RunGCRequest", len)?;
        if self.mode != 0 {
            let v = GcMode::try_from(self.mode)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.mode)))?;
            struct_ser.serialize_field("mode", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RunGcRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "mode",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Mode,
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
                            "mode" => Ok(GeneratedField::Mode),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RunGcRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.RunGCRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RunGcRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut mode__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Mode => {
                            if mode__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mode"));
                            }
                            mode__ = Some(map_.next_value::<GcMode>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RunGcRequest {
                    mode: mode__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.RunGCRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RunGcResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if self.mode != 0 {
            len += 1;
        }
        if self.unreferenced_manifests != 0 {
            len += 1;
        }
        if self.unreferenced_manifest_bytes != 0 {
            len += 1;
        }
        if self.unreferenced_blobs != 0 {
            len += 1;
        }
        if self.unreferenced_blob_bytes != 0 {
            len += 1;
        }
        if self.deleted_manifests != 0 {
            len += 1;
        }
        if self.deleted_manifest_bytes != 0 {
            len += 1;
        }
        if self.deleted_blobs != 0 {
            len += 1;
        }
        if self.deleted_blob_bytes != 0 {
            len += 1;
        }
        if self.pinned_digests != 0 {
            len += 1;
        }
        if self.protected_tags != 0 {
            len += 1;
        }
        if self.writes_paused_ms != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.RunGCResponse", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if self.mode != 0 {
            let v = GcMode::try_from(self.mode)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.mode)))?;
            struct_ser.serialize_field("mode", &v)?;
        }
        if self.unreferenced_manifests != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("unreferenced_manifests", ToString::to_string(&self.unreferenced_manifests).as_str())?;
        }
        if self.unreferenced_manifest_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("unreferenced_manifest_bytes", ToString::to_string(&self.unreferenced_manifest_bytes).as_str())?;
        }
        if self.unreferenced_blobs != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("unreferenced_blobs", ToString::to_string(&self.unreferenced_blobs).as_str())?;
        }
        if self.unreferenced_blob_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("unreferenced_blob_bytes", ToString::to_string(&self.unreferenced_blob_bytes).as_str())?;
        }
        if self.deleted_manifests != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("deleted_manifests", ToString::to_string(&self.deleted_manifests).as_str())?;
        }
        if self.deleted_manifest_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("deleted_manifest_bytes", ToString::to_string(&self.deleted_manifest_bytes).as_str())?;
        }
        if self.deleted_blobs != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("deleted_blobs", ToString::to_string(&self.deleted_blobs).as_str())?;
        }
        if self.deleted_blob_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("deleted_blob_bytes", ToString::to_string(&self.deleted_blob_bytes).as_str())?;
        }
        if self.pinned_digests != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("pinned_digests", ToString::to_string(&self.pinned_digests).as_str())?;
        }
        if self.protected_tags != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("protected_tags", ToString::to_string(&self.protected_tags).as_str())?;
        }
        if self.writes_paused_ms != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("writes_paused_ms", ToString::to_string(&self.writes_paused_ms).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RunGcResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "mode",
            "unreferenced_manifests",
            "unreferencedManifests",
            "unreferenced_manifest_bytes",
            "unreferencedManifestBytes",
            "unreferenced_blobs",
            "unreferencedBlobs",
            "unreferenced_blob_bytes",
            "unreferencedBlobBytes",
            "deleted_manifests",
            "deletedManifests",
            "deleted_manifest_bytes",
            "deletedManifestBytes",
            "deleted_blobs",
            "deletedBlobs",
            "deleted_blob_bytes",
            "deletedBlobBytes",
            "pinned_digests",
            "pinnedDigests",
            "protected_tags",
            "protectedTags",
            "writes_paused_ms",
            "writesPausedMs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            Mode,
            UnreferencedManifests,
            UnreferencedManifestBytes,
            UnreferencedBlobs,
            UnreferencedBlobBytes,
            DeletedManifests,
            DeletedManifestBytes,
            DeletedBlobs,
            DeletedBlobBytes,
            PinnedDigests,
            ProtectedTags,
            WritesPausedMs,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "mode" => Ok(GeneratedField::Mode),
                            "unreferencedManifests" | "unreferenced_manifests" => Ok(GeneratedField::UnreferencedManifests),
                            "unreferencedManifestBytes" | "unreferenced_manifest_bytes" => Ok(GeneratedField::UnreferencedManifestBytes),
                            "unreferencedBlobs" | "unreferenced_blobs" => Ok(GeneratedField::UnreferencedBlobs),
                            "unreferencedBlobBytes" | "unreferenced_blob_bytes" => Ok(GeneratedField::UnreferencedBlobBytes),
                            "deletedManifests" | "deleted_manifests" => Ok(GeneratedField::DeletedManifests),
                            "deletedManifestBytes" | "deleted_manifest_bytes" => Ok(GeneratedField::DeletedManifestBytes),
                            "deletedBlobs" | "deleted_blobs" => Ok(GeneratedField::DeletedBlobs),
                            "deletedBlobBytes" | "deleted_blob_bytes" => Ok(GeneratedField::DeletedBlobBytes),
                            "pinnedDigests" | "pinned_digests" => Ok(GeneratedField::PinnedDigests),
                            "protectedTags" | "protected_tags" => Ok(GeneratedField::ProtectedTags),
                            "writesPausedMs" | "writes_paused_ms" => Ok(GeneratedField::WritesPausedMs),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RunGcResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.RunGCResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RunGcResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut mode__ = None;
                let mut unreferenced_manifests__ = None;
                let mut unreferenced_manifest_bytes__ = None;
                let mut unreferenced_blobs__ = None;
                let mut unreferenced_blob_bytes__ = None;
                let mut deleted_manifests__ = None;
                let mut deleted_manifest_bytes__ = None;
                let mut deleted_blobs__ = None;
                let mut deleted_blob_bytes__ = None;
                let mut pinned_digests__ = None;
                let mut protected_tags__ = None;
                let mut writes_paused_ms__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Mode => {
                            if mode__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mode"));
                            }
                            mode__ = Some(map_.next_value::<GcMode>()? as i32);
                        }
                        GeneratedField::UnreferencedManifests => {
                            if unreferenced_manifests__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unreferencedManifests"));
                            }
                            unreferenced_manifests__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UnreferencedManifestBytes => {
                            if unreferenced_manifest_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unreferencedManifestBytes"));
                            }
                            unreferenced_manifest_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UnreferencedBlobs => {
                            if unreferenced_blobs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unreferencedBlobs"));
                            }
                            unreferenced_blobs__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UnreferencedBlobBytes => {
                            if unreferenced_blob_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unreferencedBlobBytes"));
                            }
                            unreferenced_blob_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DeletedManifests => {
                            if deleted_manifests__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deletedManifests"));
                            }
                            deleted_manifests__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DeletedManifestBytes => {
                            if deleted_manifest_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deletedManifestBytes"));
                            }
                            deleted_manifest_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DeletedBlobs => {
                            if deleted_blobs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deletedBlobs"));
                            }
                            deleted_blobs__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DeletedBlobBytes => {
                            if deleted_blob_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deletedBlobBytes"));
                            }
                            deleted_blob_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PinnedDigests => {
                            if pinned_digests__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinnedDigests"));
                            }
                            pinned_digests__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ProtectedTags => {
                            if protected_tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("protectedTags"));
                            }
                            protected_tags__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::WritesPausedMs => {
                            if writes_paused_ms__.is_some() {
                                return Err(serde::de::Error::duplicate_field("writesPausedMs"));
                            }
                            writes_paused_ms__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RunGcResponse {
                    factory_id: factory_id__.unwrap_or_default(),
                    mode: mode__.unwrap_or_default(),
                    unreferenced_manifests: unreferenced_manifests__.unwrap_or_default(),
                    unreferenced_manifest_bytes: unreferenced_manifest_bytes__.unwrap_or_default(),
                    unreferenced_blobs: unreferenced_blobs__.unwrap_or_default(),
                    unreferenced_blob_bytes: unreferenced_blob_bytes__.unwrap_or_default(),
                    deleted_manifests: deleted_manifests__.unwrap_or_default(),
                    deleted_manifest_bytes: deleted_manifest_bytes__.unwrap_or_default(),
                    deleted_blobs: deleted_blobs__.unwrap_or_default(),
                    deleted_blob_bytes: deleted_blob_bytes__.unwrap_or_default(),
                    pinned_digests: pinned_digests__.unwrap_or_default(),
                    protected_tags: protected_tags__.unwrap_or_default(),
                    writes_paused_ms: writes_paused_ms__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.RunGCResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TagPolicy {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_id.is_empty() {
            len += 1;
        }
        if !self.namespace_id.is_empty() {
            len += 1;
        }
        if !self.image_repo_id.is_empty() {
            len += 1;
        }
        if !self.immutable_patterns.is_empty() {
            len += 1;
        }
        if self.revision != 0 {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.TagPolicy", len)?;
        if !self.factory_id.is_empty() {
            struct_ser.serialize_field("factory_id", &self.factory_id)?;
        }
        if !self.namespace_id.is_empty() {
            struct_ser.serialize_field("namespace_id", &self.namespace_id)?;
        }
        if !self.image_repo_id.is_empty() {
            struct_ser.serialize_field("image_repo_id", &self.image_repo_id)?;
        }
        if !self.immutable_patterns.is_empty() {
            struct_ser.serialize_field("immutable_patterns", &self.immutable_patterns)?;
        }
        if self.revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("revision", ToString::to_string(&self.revision).as_str())?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TagPolicy {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_id",
            "factoryId",
            "namespace_id",
            "namespaceId",
            "image_repo_id",
            "imageRepoId",
            "immutable_patterns",
            "immutablePatterns",
            "revision",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryId,
            NamespaceId,
            ImageRepoId,
            ImmutablePatterns,
            Revision,
            UpdatedAt,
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
                            "factoryId" | "factory_id" => Ok(GeneratedField::FactoryId),
                            "namespaceId" | "namespace_id" => Ok(GeneratedField::NamespaceId),
                            "imageRepoId" | "image_repo_id" => Ok(GeneratedField::ImageRepoId),
                            "immutablePatterns" | "immutable_patterns" => Ok(GeneratedField::ImmutablePatterns),
                            "revision" => Ok(GeneratedField::Revision),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TagPolicy;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.TagPolicy")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TagPolicy, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_id__ = None;
                let mut namespace_id__ = None;
                let mut image_repo_id__ = None;
                let mut immutable_patterns__ = None;
                let mut revision__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryId => {
                            if factory_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryId"));
                            }
                            factory_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NamespaceId => {
                            if namespace_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("namespaceId"));
                            }
                            namespace_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ImageRepoId => {
                            if image_repo_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("imageRepoId"));
                            }
                            image_repo_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ImmutablePatterns => {
                            if immutable_patterns__.is_some() {
                                return Err(serde::de::Error::duplicate_field("immutablePatterns"));
                            }
                            immutable_patterns__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TagPolicy {
                    factory_id: factory_id__.unwrap_or_default(),
                    namespace_id: namespace_id__.unwrap_or_default(),
                    image_repo_id: image_repo_id__.unwrap_or_default(),
                    immutable_patterns: immutable_patterns__.unwrap_or_default(),
                    revision: revision__.unwrap_or_default(),
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.TagPolicy", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UntrustedClientMetadata {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.annotations.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.import_source_ref.is_some() {
            len += 1;
        }
        if self.import_source_digest.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.UntrustedClientMetadata", len)?;
        if !self.annotations.is_empty() {
            struct_ser.serialize_field("annotations", &self.annotations)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.import_source_ref.as_ref() {
            struct_ser.serialize_field("import_source_ref", v)?;
        }
        if let Some(v) = self.import_source_digest.as_ref() {
            struct_ser.serialize_field("import_source_digest", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UntrustedClientMetadata {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "annotations",
            "labels",
            "import_source_ref",
            "importSourceRef",
            "import_source_digest",
            "importSourceDigest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Annotations,
            Labels,
            ImportSourceRef,
            ImportSourceDigest,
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
                            "annotations" => Ok(GeneratedField::Annotations),
                            "labels" => Ok(GeneratedField::Labels),
                            "importSourceRef" | "import_source_ref" => Ok(GeneratedField::ImportSourceRef),
                            "importSourceDigest" | "import_source_digest" => Ok(GeneratedField::ImportSourceDigest),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UntrustedClientMetadata;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.UntrustedClientMetadata")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UntrustedClientMetadata, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut annotations__ = None;
                let mut labels__ = None;
                let mut import_source_ref__ = None;
                let mut import_source_digest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Annotations => {
                            if annotations__.is_some() {
                                return Err(serde::de::Error::duplicate_field("annotations"));
                            }
                            annotations__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::ImportSourceRef => {
                            if import_source_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("importSourceRef"));
                            }
                            import_source_ref__ = map_.next_value()?;
                        }
                        GeneratedField::ImportSourceDigest => {
                            if import_source_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("importSourceDigest"));
                            }
                            import_source_digest__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UntrustedClientMetadata {
                    annotations: annotations__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    import_source_ref: import_source_ref__,
                    import_source_digest: import_source_digest__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.UntrustedClientMetadata", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdatePinRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.digest.is_empty() {
            len += 1;
        }
        if self.kind != 0 {
            len += 1;
        }
        if !self.note.is_empty() {
            len += 1;
        }
        if self.expected_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.UpdatePinRequest", len)?;
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if self.kind != 0 {
            let v = ImagePinKind::try_from(self.kind)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.kind)))?;
            struct_ser.serialize_field("kind", &v)?;
        }
        if !self.note.is_empty() {
            struct_ser.serialize_field("note", &self.note)?;
        }
        if self.expected_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_revision", ToString::to_string(&self.expected_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdatePinRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "digest",
            "kind",
            "note",
            "expected_revision",
            "expectedRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Digest,
            Kind,
            Note,
            ExpectedRevision,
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
                            "digest" => Ok(GeneratedField::Digest),
                            "kind" => Ok(GeneratedField::Kind),
                            "note" => Ok(GeneratedField::Note),
                            "expectedRevision" | "expected_revision" => Ok(GeneratedField::ExpectedRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdatePinRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.UpdatePinRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdatePinRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut digest__ = None;
                let mut kind__ = None;
                let mut note__ = None;
                let mut expected_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value::<ImagePinKind>()? as i32);
                        }
                        GeneratedField::Note => {
                            if note__.is_some() {
                                return Err(serde::de::Error::duplicate_field("note"));
                            }
                            note__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedRevision => {
                            if expected_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedRevision"));
                            }
                            expected_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdatePinRequest {
                    digest: digest__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    note: note__.unwrap_or_default(),
                    expected_revision: expected_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.UpdatePinRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateTagPolicyRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.immutable_patterns.is_empty() {
            len += 1;
        }
        if self.expected_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.factory.v1.UpdateTagPolicyRequest", len)?;
        if !self.immutable_patterns.is_empty() {
            struct_ser.serialize_field("immutable_patterns", &self.immutable_patterns)?;
        }
        if self.expected_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_revision", ToString::to_string(&self.expected_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateTagPolicyRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "immutable_patterns",
            "immutablePatterns",
            "expected_revision",
            "expectedRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ImmutablePatterns,
            ExpectedRevision,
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
                            "immutablePatterns" | "immutable_patterns" => Ok(GeneratedField::ImmutablePatterns),
                            "expectedRevision" | "expected_revision" => Ok(GeneratedField::ExpectedRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateTagPolicyRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.factory.v1.UpdateTagPolicyRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateTagPolicyRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut immutable_patterns__ = None;
                let mut expected_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ImmutablePatterns => {
                            if immutable_patterns__.is_some() {
                                return Err(serde::de::Error::duplicate_field("immutablePatterns"));
                            }
                            immutable_patterns__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedRevision => {
                            if expected_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedRevision"));
                            }
                            expected_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateTagPolicyRequest {
                    immutable_patterns: immutable_patterns__.unwrap_or_default(),
                    expected_revision: expected_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.factory.v1.UpdateTagPolicyRequest", FIELDS, GeneratedVisitor)
    }
}
