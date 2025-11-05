// 引入actix_web框架中的web模块（包含路由相关功能）以及App和HttpServer结构体
use actix_web::{
    web::{self, Data},
    App, HttpServer,
};
// 引入MongoDB客户端
use mongodb::Client;

// 主函数入口，使用actix_web的main宏标记为异步运行时
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 创建MongoDB客户端实例，连接到本地MongoDB数据库，认证用户为root，密码为example
    let client = Client::with_uri_str("mongodb://root:example@localhost:27017")
        .await
        .unwrap();
    // 创建HTTP服务器实例
    HttpServer::new(move || {
        // 创建新的应用实例
        App::new()
            // 将MongoDB数据库实例注册为应用程序数据，供后续路由处理函数使用
            .app_data(Data::new(client.database("otus")))
            // 注册一个资源路由，处理/users路径的POST请求，调用users模块中的save_new函数保存新用户
            .service(web::resource("/users").route(web::post().to(users::web::save_new)))
            // 注册另一个资源路由，处理/users/{username}路径的GET请求，调用users模块中的find函数查找用户
            .service(web::resource("/users/{username}").route(web::get().to(users::web::find)))
    })
    // 绑定服务器监听地址和端口
    .bind("127.0.0.1:8080")?
    // 启动服务器运行
    .run()
    // 等待服务器运行完成
    .await
}

// 定义用户模块
mod users {
    // 引入MongoDB的Bson类型
    use mongodb::bson::Bson;
    // 引入serde库用于序列化和反序列化
    use serde::{Deserialize, Serialize};

    // 定义新用户结构体，派生常用的trait以便于使用
    #[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
    pub struct NewUser {
        // 用户名字段
        pub username: String,
        // 邮箱字段
        pub email: String,
    }

    // 定义用户结构体
    #[derive(Clone, PartialEq, Deserialize, Serialize)]
    pub struct User {
        // 用户ID字段，使用Bson类型
        pub _id: Bson,
        // 用户名字段
        pub username: String,
        // 邮箱字段
        pub email: String,
    }

    // 定义web处理模块
    pub mod web {
        // 从父模块引入NewUser结构体
        use super::NewUser;
        // 从父模块引入User结构体
        use super::User;
        // 引入actix_web相关类型
        use actix_web::{
            web::{Data, Json, Path},
            HttpResponse,
        };
        // 引入MongoDB数据库类型
        use mongodb::Database;

        // 处理保存新用户的异步函数
        pub async fn save_new(mongo: Data<Database>, new_user: Json<NewUser>) -> HttpResponse {
            // 匹配处理结果
            match new_user.into_inner().save(&mongo).await {
                // 如果成功保存，返回200 OK状态和空JSON响应
                Ok(()) => HttpResponse::Ok().json(()),
                // 如果出现错误，返回500内部服务器错误和错误信息
                Err(err) => HttpResponse::InternalServerError().json(err),
            }
        }

        // 处理查找用户的异步函数
        pub async fn find(mongo: Data<Database>, username: Path<String>) -> HttpResponse {
            // 匹配查询结果
            match User::find(username.into_inner().as_str(), &mongo).await {
                // 如果找到用户，返回200 OK状态和用户JSON响应
                Ok(user) => HttpResponse::Ok().json(user),
                // 如果出现错误，返回500内部服务器错误和错误信息
                Err(err) => HttpResponse::InternalServerError().json(err),
            }
        }
    }

    // 定义数据库操作模块
    mod db {
        // 从父模块引入NewUser和User结构体
        use super::{NewUser, User};
        // 引入MongoDB相关类型
        use mongodb::{bson::doc, Database};

        // 定义用户集合名称常量
        const USERS_COLLECTION: &str = "users";

        // 为NewUser实现方法
        impl NewUser {
            // 保存新用户的异步方法
            pub async fn save(&self, mongo: &Database) -> Result<(), String> {
                // 在MongoDB中插入新用户文档
                mongo
                    .collection::<NewUser>(USERS_COLLECTION)
                    .insert_one(self, None)
                    .await
                    // 如果出错，将错误信息格式化为字符串
                    .map_err(|err| format!("DB_ERROR: {:?}", err))?;
                // 返回成功结果
                Ok(())
            }
        }

        // 为User实现方法
        impl User {
            // 根据用户名查找用户的异步方法
            pub async fn find(username: &str, mongo: &Database) -> Result<Self, String> {
                // 在MongoDB中查找匹配用户名的第一个用户文档
                match mongo
                    .collection::<User>(USERS_COLLECTION)
                    .find_one(doc! {"username": username}, None)
                    .await
                {
                    // 如果找到了用户，返回该用户
                    Ok(Some(user)) => Ok(user),
                    // 如果没有找到用户，返回用户未找到错误
                    Ok(None) => Err(format!("USER_NOT_FOUND: {}", username)),
                    // 如果出现数据库错误，返回数据库错误信息
                    Err(err) => Err(format!("DB_ERROR: {:?}", err)),
                }
            }
        }
    }
}