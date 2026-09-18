CREATE USER simplechat_community_user WITH PASSWORD :'user_password';

CREATE DATABASE simplechat_community OWNER simplechat_community_user;

CREATE SCHEMA IF NOT EXISTS public;