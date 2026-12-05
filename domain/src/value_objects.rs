mod groupid;
mod userid;
mod username;
mod userpassword;

pub use groupid::GroupID;

pub use userid::UserID;
pub use username::Username;
pub use userpassword::UserPassword;

pub type UserEmail = Username; // TODO are we sure this will be useful and not confusing?
