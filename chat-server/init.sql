CREATE USER simplechat_chat_user WITH PASSWORD :'user_password';

CREATE DATABASE simplechat_chat OWNER simplechat_chat_user;

CREATE SCHEMA IF NOT EXISTS public;