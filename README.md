# Laravel Rust + SQLite в Docker

Тестовый проект для локальной разработки: один контейнер, Rust, Node.js,
Laravel CLI и SQLite. Интерфейс использует Vue 3, Inertia и TypeScript.
Дополнительно устанавливать их на компьютер не нужно.

## Первый запуск

Из этой папки соберите образ и создайте таблицы:

```sh
docker compose build
docker compose run --rm app laravel migrate
```

Затем запустите приложение:

```sh
docker compose up
```

Откройте <http://localhost:8000>. Первая компиляция Rust может занять много
времени. Для остановки нажмите Ctrl+C.

## Разработка

- Исходники приложения находятся в `app/`, маршруты — в `app/src/routes/`.
- База SQLite создаётся в `app/storage/app/database.sqlite` и сохраняется при
  пересоздании контейнера. Файл содержит локальные данные, не добавляйте его в Git.
- Порт 5173 используется Vite для обновления фронтенда; оба порта доступны
  только с этого компьютера.
- Кеш Cargo хранится в Docker volumes. Не удаляйте volumes, если хотите сохранить кеш.

Примеры команд в отдельном терминале, пока контейнер запущен:

```sh
docker compose exec app laravel route:list
docker compose exec app cargo test
```

Обычная остановка без удаления данных:

```sh
docker compose down
```

Laravel Rust находится в бета-версии и требует Rust 1.99 или новее. Образ
берёт актуальный стабильный Rust; если он устарел локально, обновите базовый
образ командой `docker compose build --pull`.
