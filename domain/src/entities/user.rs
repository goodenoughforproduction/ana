use crate::entities::group::GroupEntity;
use crate::entities::permission::PermissionEntity;
use crate::errors;
use crate::traits::ValidateInstanceState;
use crate::value_objects::*;

#[derive(Debug, Clone)]
pub struct UserEntity {
    pub id: UserID,
    pub username: Username,
    pub password: UserPassword,
    pub groups: Vec<GroupEntity>,
}

impl UserEntity {
    pub fn new(
        username: Username,
        password: UserPassword,
        groups: Vec<GroupEntity>,
    ) -> Result<Self, errors::UserEntityError> {
        Ok(Self {
            id: UserID::default(),
            username,
            password,
            groups,
        })
    }
    pub fn change_password(
        &mut self,
        new_password: UserPassword,
    ) -> Result<(), errors::UserEntityError> {
        if self.password.value == new_password.value {
            return Err(errors::UserEntityError::IdenticalNewPassword);
        }
        self.password = new_password;
        Ok(())
    }
    pub fn has_at_least_one_group(&self) -> bool {
        !self.groups.is_empty()
    }
    pub fn remove_group(&mut self, group: &GroupEntity) {
        self.groups.retain(|g| g.id.value != group.id.value);
    }
    pub fn has_permission(&self, permission: &PermissionEntity) -> bool {
        for g in self.groups.iter() {
            if g.permissions.iter().any(|p| p.name == permission.name) {
                return true;
            }
        }
        false
    }
    pub fn is_password_a_match(&self, password: &UserPassword) -> bool {
        self.password.value == password.value
    }
    pub fn get_email(&self) -> UserEmail {
        self.username.clone()
    }
}

impl ValidateInstanceState<errors::UserEntityError> for UserEntity {
    fn validate(&self) -> Result<(), errors::UserEntityError> {
        if !self.has_at_least_one_group() {
            Err(errors::UserEntityError::UserHasNoGroups)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod test {
    use base64::Engine;
    use string_from::Str;

    use super::*;

    /// A user needs at least ONE group
    #[test]
    fn a_user_must_have_at_least_one_group() {
        let salt = "secret salt phrase";
        let b64_salt_string = base64::engine::general_purpose::STANDARD.encode(salt);
        let minimal_length = None;
        let maximum_length = None;
        let password_value = Str!("1234567890123456");
        let userpassword = UserPassword::new(
            password_value,
            Some(&b64_salt_string),
            minimal_length,
            maximum_length,
        )
        .unwrap();
        let email = Str!("foo@bar.com");
        let username = Username::new(email).unwrap();
        let g = GroupEntity::new(Str!("group1"));
        let mut u = UserEntity::new(username, userpassword, vec![g.clone()]).unwrap();
        u.remove_group(&g);
        assert!(u.validate().is_err());
    }

    #[test]
    fn a_user_has_no_permission_to_foo() {
        let salt = "secret salt phrase";
        let b64_salt_string = base64::engine::general_purpose::STANDARD.encode(salt);
        let minimal_length = None;
        let maximum_length = None;
        let password_value = Str!("1234567890123456");
        let userpassword = UserPassword::new(
            password_value,
            Some(&b64_salt_string),
            minimal_length,
            maximum_length,
        )
        .unwrap();
        let email = Str!("foo@bar.com");
        let username = Username::new(email).unwrap();

        let p = PermissionEntity::new(Str!("Can Bar"));
        let mut g = GroupEntity::new(Str!("group1"));
        g.add_permission(p);

        let u = UserEntity::new(username, userpassword, vec![g.clone()]).unwrap();

        let p_can_foo = PermissionEntity::new(Str!("Can Foo"));
        assert!(!u.has_permission(&p_can_foo))
    }

    #[test]
    fn a_user_has_permission_to_bar() {
        // Building Password
        let salt = "secret salt phrase";
        let b64_salt_string = base64::engine::general_purpose::STANDARD.encode(salt);
        let minimal_length = None;
        let maximum_length = None;
        let password_value = Str!("1234567890123456");
        let userpassword = UserPassword::new(
            password_value,
            Some(&b64_salt_string),
            minimal_length,
            maximum_length,
        )
        .unwrap();
        // Building Username
        let email = Str!("foo@bar.com");
        let username = Username::new(email).unwrap();
        // Building Groups
        let p = PermissionEntity::new(Str!("Can Bar"));
        let mut g = GroupEntity::new(Str!("group1"));
        g.add_permission(p.clone());
        // Building User
        let u = UserEntity::new(username, userpassword, vec![g.clone()]).unwrap();
        assert!(u.has_permission(&p))
    }

    #[test]
    fn a_user_has_matched_password() {
        let salt = "secret salt phrase";
        let b64_salt_string = base64::engine::general_purpose::STANDARD.encode(salt);
        let minimal_length = None;
        let maximum_length = None;
        let password_value = Str!("1234567890123456");
        let userpassword = UserPassword::new(
            password_value,
            Some(&b64_salt_string),
            minimal_length,
            maximum_length,
        )
        .unwrap();
        let email = Str!("foo@bar.com");
        let username = Username::new(email).unwrap();
        let g = GroupEntity::new(Str!("group1"));
        let u = UserEntity::new(username, userpassword, vec![g.clone()]).unwrap();

        let retyped_password_value = Str!("1234567890123456");
        let retyped_password = UserPassword::new(
            retyped_password_value,
            Some(&b64_salt_string),
            minimal_length,
            maximum_length,
        )
        .unwrap();
        assert!(u.is_password_a_match(&retyped_password));
    }
}
