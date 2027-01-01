<p align="center"><img src="docs/logo.svg" width="120" alt="carb"></p>
<p align="center"><a href="README.md"><picture><img src="docs/lang/ru-on.svg" height="40" alt="Русский"></picture></a> &nbsp; <a href="README.en.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/lang/en-dark.svg"><img src="docs/lang/en.svg" height="40" alt="English"></picture></a></p>

# carb

**Инструмент для создания приложений, который поможет вам раскрыться на полную!**

Один код на Rust, а из него Android, веб, Windows и Linux.

<table>
<tr><td width="200"><picture><img src="docs/points/tiny.svg" width="200" alt=""></picture></td><td>

**Крошечные.** Приложение начинается с 32 КБ в вебе, 39 КБ как `.apk` и 71 КБ как `.exe`, а дальше растёт только от того, что вы сами добавите.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/batteries.svg" width="200" alt=""></picture></td><td>

**Батарейки в комплекте.** От NFC до автозапуска, от будильника до биометрии, от чтения QR до микрофона.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/pay.svg" width="200" alt=""></picture></td><td>

**Платите лишь за то, что используете.** Одно слово в `Cargo.toml` — и возможность подключена. Нет слова — нет ни байта. Забыли слово? Компилятор подскажет какое.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/flexible.svg" width="200" alt=""></picture></td><td>

**Гибкость.** Берите готовые элементы или создавайте свои, с любой логикой и любым внешним видом.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/cross.svg" width="200" alt=""></picture></td><td>

**Кроссплатформенность без мучений.** Одна команда собирает приложение сразу под все системы, без возни с Gradle, npm и WebView.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/renderer.svg" width="200" alt=""></picture></td><td>

**Собственная отрисовка.** Перерисовывается только изменившаяся часть экрана. Ничего не изменилось — ничего и не рисуется.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/panics.svg" width="200" alt=""></picture></td><td>

**Без паники.** Если код может запаниковать, приложение не соберётся, а сборка назовёт виновную функцию.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/alone.svg" width="200" alt=""></picture></td><td>

**Ноль зависимостей.** carb не тянет в ваше приложение ни одного стороннего пакета, который могут забросить или взломать.

</td></tr>
</table>

> [!WARNING]
> **1.0 alpha.** carb ещё молодой и зелёный. Он создавался с упором на стабильность и надёжность, но что-то могло ускользнуть. Если нашли это, дайте знать в [issue](https://github.com/smir-ant/carb/issues) или пришлите pull request.
>
> Пока нет: сети, iOS и macOS. Для разработки пока нужен компьютер с Windows, а готовые приложения работают на всех четырёх системах.

## Начало

Нужны git и [Rust](https://rustup.rs) 1.99 или новее.

```sh
git clone https://github.com/smir-ant/carb
cd carb
cargo carb new ../my-app    # новый проект
cd ../my-app
cargo run                   # запустить
cargo carb all              # собрать под все системы
```

```text
dist/my-app-arm64.apk    Android
dist/my-app-arm64.aab    Google Play: когда есть свой ключ, `cargo carb help android`
dist/my-app.html         веб: wasm и всё остальное в одном файле
dist/my-app.exe          Windows
dist/my-app-linux        Linux
```

## Справка

```sh
cargo carb help           # всё, что есть
cargo carb help camera    # как подключить камеру
cargo carb help button    # как поставить кнопку
cargo carb help own       # как написать свою часть
```

Она берётся из самого кода, поэтому не устаревает. Все возможности и слова, которыми их подключают, — [одним списком](https://github.com/smir-ant/carb/blob/main/crates/carb/Cargo.toml). Всё это в деле показывает [polygon](https://smir-ant.github.io/carb/polygon/), прямо в браузере, а код его лежит в [`examples/polygon`](https://github.com/smir-ant/carb/tree/main/examples/polygon).

А самый короткий пример, «Hello, world!» на экране и ничего лишнего, — [`examples/hello`](https://github.com/smir-ant/carb/tree/main/examples/hello).

Пишете вместе с ИИ? Команда `cargo carb new` вместе с проектом создаёт файл `AGENTS.md` — подсказку для ИИ, как работать с carb.

## Обновления

`git pull` в папке carb. При обновлении полная обратная совместимость не гарантируется.

## Лицензия

[MPL-2.0](LICENSE), если коротко:

* **Ваше приложение ваше**, как и элементы с дополнениями, которые вы написали для carb. Их код открывать не нужно, их можно продавать.
* **Изменили сам carb** и раздаёте его? Откройте изменённые файлы.
* **Раздаёте приложение?** Дайте ссылку на эту страницу.

carb создан для творчества и не ограничивает заработок: мы рады и вашему росту, и нашему.

Изменяя оригинал, оставайтесь открытыми, а ещё лучше — предложите своё пожелание или правку в [issue](https://github.com/smir-ant/carb/issues) или pull request. Так лучше станет у всех, а carb будет расти в одном месте и безопасно. Слежку и вред, которые кто-то встроит в свою копию, мы осуждаем и за них не отвечаем.

У шрифта из примеров, Roboto, своя лицензия, она лежит рядом с ним.

## Почему carb

<table>
<tr><td width="180"><picture><img src="docs/carbyne.svg" width="180" alt="Карбин, форма углерода"></picture></td><td>

Это сокращение от **карбина** (carbyne). Так называют углерод, вытянутый в цепочку толщиной в один атом. По [расчётам](https://arxiv.org/abs/1308.2258), он прочнее на разрыв, чем любой известный материал того же веса.

Лёгкий и прочный, как и carb.

</td></tr>
</table>

## Об ИИ

Проект создан с помощью ИИ. Но это просто инструмент, и в умелых руках это кратное усиление: проверить больше концепций, перебрать все пути вплоть до ассемблера, сопоставить логи, попытаться сломать свои же решения, копаться в куче документации и особенностях платформ. Это про раскрытие потенциала, про синтез и продумывание, а не про «сделай красиво и не допускай ошибок».
