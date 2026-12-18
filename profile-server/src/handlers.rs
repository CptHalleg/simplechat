use server_shared::routes::Context;
use shared::path::PathRoot;
use shared::path::UserId;
use shared::path::UserId4;
use shared::path::Users;
use shared::payloads::InCreateUser;
use shared::payloads::NoPayload;
use shared::payloads::OutCreateUser;
use shared::payloads::OutGetUser;
use shared::route::SpecificUserRoute;
use shared::route::TestRoute;
use shared::route::UsersRoute;
use shared::types::User;

use shared::types::UserHandle;

pub async fn create_user(
    context: Context,
    _: Users,
    payload: InCreateUser,
) -> Result<OutCreateUser, String> {
    let result = sqlx::query!(
        "
    INSERT INTO users (user_name, display_name)
    VALUES ($1, $2)
    RETURNING id, user_name, display_name
    ",
        payload.name,
        payload.name,
    )
    .fetch_one(&context.pool)
    .await
    .unwrap();

    let out = OutCreateUser {
        user: User {
            handle: UserHandle {
                server: context.me_url,
                user_name: payload.name.clone(),
            },
            display_name: payload.name.clone(),
        },
    };
    Ok(out)
}

pub async fn get_user(
    context: Context,
    _: UserId,
    payload: NoPayload,
) -> Result<OutGetUser, String> {
    let out = OutGetUser {
        user: User {
            handle: UserHandle {
                server: context.me_url,
                user_name: UserHandle::new_random().user_name,
            },
            display_name: String::from("display_name"),
        },
    };
    Ok(out)
}

pub async fn get_test(
    context: Context,
    _: UserId4,
    payload: NoPayload,
) -> Result<NoPayload, String> {
    Ok(NoPayload)
}
