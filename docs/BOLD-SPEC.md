# BOLD Language Specification

Version 1.6. BOLD is the in-house programming language of BOLD Ventures. Always capitalized. Never suffixed: it is not BOLD Lang, BOLD Code, or BOLD Tech. It is BOLD.

## Identity

Official name: BOLD. File extension: .bold, used universally for all source files. CLI and compiler binary: bld, built completely in Rust, distributed as a single native executable with no runtime dependencies. Primary commands: `bld run <file>.bold` executes a program, `bld build <file>.bold` turns an app into one HTML file, with the icons and the offline part beside it if the app is installable (or a program into JavaScript), `bld dev <file>.bold` serves an app, reloads it on every save and gives it a small data server and a stand-in for BOLD Base to build against (`--live` uses the real one), `bld check <file>.bold` compiles and reports diagnostics without running, `bld fmt <file>.bold` formats source in place, `bld base <file>.bold` lists the shared data an app keeps and `bld base push` sets it up, and `bld lsp` is the language server that editors start for problems, completion and explanations as you type.

## Philosophy

BOLD stands on three convictions. Code should read like intent: explicit declarations, no ambiguity, no cleverness at the reader's expense. Excellence is the floor: strict static typing catches mistakes at compile time, and the app layer ships the full BOLD design system by default. The work is worship: built to Colossians 3:23, whatever you do, work at it with all your heart.

## The two layers

BOLD is one language with two layers, the same relationship Swift has to SwiftUI.

The core layer is a strictly typed, general-purpose language for logic, data, and systems work. It uses fn, let, mut, struct, and braces, and it runs through the Rust-built bld runtime.

The app layer is a declarative dialect for describing user interfaces (app, page, hero, grid, card). The app layer compiler turns a .bold app description into a finished, deployable web app with the BOLD design system baked in. Since 1.1 both layers are one compiler, and one file can hold both: the structs, functions and actions of an app are written in the core language and checked by the same type checker.

## Core layer

### Program structure

Every executable program has a main function. Modules are brought in with import.

    import system

    fn main() {
        system.print("Hello, World!")
    }

### Types

BOLD is strictly and statically typed. Primitive types: Int (64-bit signed integer), Float (64-bit floating point), String, Bool. Unit is the type of functions that return nothing. Struct types are user-defined. `[Int]` is a list of Int, and lists hold any type, including structs and other lists. There are no implicit conversions anywhere in the language: Int plus Float is a compile-time error, by design.

### Variables

let declares an immutable binding. mut declares a mutable one. Type annotations are optional where the type can be inferred.

    let message: String = "Engine Active"
    let inferred = "Implicit Type"
    mut counter: Int = 0
    counter = counter + 1

Reassigning a let binding is a compile-time error with a diagnostic that names the fix.

### Control flow

Conditions take no parentheses. Braces are mandatory.

    if systemLoad > 90 {
        system.print("Critical Overhead")
    } else if systemLoad > 70 {
        system.print("Warning Balance")
    } else {
        system.print("System Nominal")
    }

    for i in 0..5 {
        system.print(i)
    }

    while count < 10 {
        count = count + 1
    }

    for deal in deals {
        system.print(deal.name)
    }

    for deal, i in deals {
        system.print("{i}: {deal.name}")
    }

Ranges are half-open: 0..5 yields 0, 1, 2, 3, 4. Range bounds must be Int. Conditions must be Bool. A loop over a list visits the items the list had when the loop began.

### Functions

Parameters are explicitly typed. Return types follow an arrow. A function with a declared return type must return on every path; the type checker proves it.

    fn calculateBonus(dev: Developer, rating: Float) -> Float {
        if dev.experienceYears > 5 {
            return rating * 1500.00
        }
        return rating * 500.00
    }

### Structs

    struct Developer {
        name: String
        experienceYears: Int
        isActive: Bool
    }

    let senior = Developer { name: "Andras", experienceYears: 8, isActive: true }
    system.print(senior.name)

Struct literals must provide every field with the correct type. Field access uses dot notation. A struct cannot contain itself directly, but it can hold a list of itself.

### Lists

    mut scores = [90, 85]
    scores = scores.add(100)
    scores[0] = 95
    system.print(scores[0])
    system.print(scores.length())

    let empty: [String] = []

Items are numbered from 0. Reading or changing an item that is not there is a runtime error. An empty list needs a type annotation, because there is nothing to infer it from.

### Questions about a list

    let open = deals.filter(d => !d.won)
    let names = deals.map(d => d.name)
    let biggest = deals.sortBy(d => -d.value).take(3)
    let total = deals.sum(d => d.value)
    let wins = deals.count(d => d.won)
    if deals.any(d => d.value > 10000) { system.print("A big one") }

Seven list methods take a rule for one item, written as a name, `=>`, and an expression. filter keeps the items whose rule is true. map gives a list of what the rule gives. sortBy orders the items by an Int, Float or String, lowest first, and items that tie keep their order; text is ordered by its characters, so use lower() to ignore capitals. any and all give a Bool, count gives how many items the rule is true for, and sum adds up an Int or a Float. A rule can read the variables around it. It exists only as the argument of one of these methods: it is not a value that can be stored or passed on.

### Values stay yours

Every value in BOLD behaves like a number: assigning or passing it gives the receiver its own copy, and changing one never changes another. Fields and items can be changed in place when the variable is mut, at any depth:

    order.lines[0].count = 3

The compiler copies only when two names really do share a value, so growing a list in a loop stays fast.

### Text with values inside

    system.print("Hello {name}, you have {deals.length()} deals")
    system.print("Next: {(count + 1)}")

A brace followed by a letter or an opening parenthesis starts a value. Int, Float, String and Bool can be placed in text. Any other brace is ordinary text, and `\{` writes a plain brace anywhere.

### Built-in methods

String: length(), upper(), lower(), trim(), contains(text), split(separator), toInt(fallback), toFloat(fallback), encoded() for use inside a web address. Int: toFloat(). Float: toInt() drops the fraction, format(places) gives text with fixed decimals. List: length(), add(item), removeAt(index), contains(item), reversed(), take(count) for the first items, join(separator) for lists of String, and the seven methods that take a rule: filter, map, sortBy, any, all, count and sum. Methods return new values and never change the original.

### Operators

Arithmetic: + - * / % (two Ints or two Floats; + also concatenates two Strings). Int arithmetic that does not fit in 64 bits is a runtime error, never a wrong answer. Comparison: < > <= >= (numeric). Equality: == != (same type on both sides; structs and lists compare by content). Logic: && || ! (Bool only, with short-circuit evaluation). Unary minus negates numbers.

### The system module

import system exposes the standard output interface. Current surface: system.print(value) prints any value followed by a newline. The module grows in 1.x (system.read, system.time, system.env) without breaking existing programs.

### Diagnostics

bld reports errors with the kind, file, line, message, and the offending source line. Type errors are reported together, all of them in one pass, and misspelled names come with a suggestion. Categories: syntax errors (lexing), parse errors (structure), type errors (checking), and runtime errors (execution, such as division by zero). Sample real diagnostics:

    type error [main.bold:3] x is declared as Int but assigned a String
    type error [main.bold:4] locked is immutable (declared with let). Declare it with mut to allow reassignment
    type error [main.bold:3] cannot add Int and Float. BOLD is strictly typed and does not convert implicitly
    type error [main.bold:2] function f declares return type Int but does not return on every path

## App layer

The app layer describes interfaces declaratively with indentation as structure. app names the application and selects a theme (gold, midnight, ember, light); page declares routed pages; data blocks declare fixed collections once and grids or lists render them with from. Compilation produces a single self-contained index.html with routing, SEO metadata, responsive layout, and the BOLD Studios footer credit. A page with no state ships no JavaScript of its own.

### Elements

Containers: hero, section "Label", grid 3, row, column, card "Title" "Text", list, item "Text". Content: title, subtitle, heading, text, stat "Label" "Value", verse "Words" "Reference", image "address" "description", spacer 40, avatar "Name" (initials, or a picture when an address follows), badge "Text", divider. icon "name". Navigation: button "Label" goto Page, link "Label" "address", cta "Label" goto Page. Forms: input "Label" bind state (add secret for a password), area "Label" bind state, check "Label" bind state, and select "Label" bind state or tabs "Label" bind state with option "Text" lines under them. Tables: table "Column" "Column" with line "Cell" "Cell" rows under it. Over the page: dialog "Title" bind state.

A few words adjust how an element sits or reads. row takes spread, end, center, tight and top. column takes tight and center. text takes small, strong and center. button takes small, quiet and round. avatar and icon take small.

Since 1.5 there are also menu, chart with point, progress, photo and skeleton, each described below. text takes bright, for full color. button, menu and photo take plain, for no outline. link takes small and strong. A page takes narrow, for one slim column.

Since 1.6 there are also video, audio, gallery, search with result, and reached, each described below. video and audio take poster and loop, and video takes captions and auto. The app line takes icon and installable. These take reveal, to come into view as a person scrolls to them: section, row, column, card, grid, list, title, subtitle, heading, text, image, stat, verse, chart, table, video, audio and gallery.

Any text may contain values: `heading "Welcome {name}"`.

A line that is indented belongs to the line above it that is indented less. Nothing goes under a state, an action, a struct or an import, so an indented line there does not build. Text closes on the line it starts on.

### Apps in several files

    import "cards.bold"
    import "pages/settings.bold"

An import at the left edge adds what is in another file. The path starts from the file it is written in. The other file can hold anything but an app line: pages, components, state, actions, structs, collections, or more imports. Each file is added once, however many files import it, and every mistake names the file it is in. Programs can be split the same way.

### Pages for one thing

    page Post(id: String) at "/post/{id}" icon "chat"
      each p in posts.filter(p => p.id == id) by p.id
        text "{p.text}"

    page Home at "/"
      each p in posts by p.id
        link "{p.title}" goto Post(p.id)

A page may take values, Int or String, and its address says where each one goes, as a part of its own between slashes. goto gives the values, checked like a call. They are written into the address safely, whatever is in them, so every post or person has a link that can be shared, saved and opened again. An address with something that does not fit, such as letters where an Int belongs, opens the first page.

State, derived values, loads and shared data written under such a page may use its values. Nothing is fetched for a page until somebody opens it. A page with values is never listed in the navigation, and the word quiet keeps any other page out of it.

goto also works in an action, and `goto back` returns to the page before. Going back returns to where that page was scrolled to.

    card goto Post(p.id) as "post-{p.id}"
      text "{p.text}"

goto on a card or a row makes all of it one link, and the buttons and links inside still work. as names what an element shows. When elements on two pages have the same name, the one moves to the place of the other as the page changes. as goes on row, column, card, title, heading, text, avatar, badge, stat and image.

### State

    state count = 0
    state deals: [Deal] = []
    derive total = sum(deals)

state declares a value that can change. derive declares one worked out from states, derives and functions above it. Both can be read anywhere in the interface. Everything that reads them stays correct by itself.

### Actions

    action addDeal() {
        deals = deals.add(Deal { name: draft, value: 0 })
        draft = ""
    }

Actions are the only code that may change state. The page updates once, when the action finishes. A fn cannot see state at all, which keeps functions pure: pass in what they need. A derived value read inside an action is always current, even just after a change.

### Behavior

    button "Add" disabled draft == "" do addDeal()
    button "Reset" quiet do count = 0
    input "Deal name" bind draft do addDeal()
    check "{todo.text}" bind todos[i].done
    card "{deal.name}" active deal.id == chosen

do runs an action or one assignment. On an input it runs when Enter is pressed. bind connects a field to a state, including a field inside a struct or a list item. disabled and active take a Bool. quiet gives a button a lighter look.

### Conditions and repetition

    if deals.length() == 0
      text "No deals yet."
    else if deals.length() == 1
      text "One deal."
    else
      each deal, i in deals by deal.id
        card "{deal.name}" "Number {i}"

by names an Int or String that is unique to each item. With it, rows keep their identity, focus and typed text when the list is reordered.

### Components

    component DealCard(deal: Deal)
      card "{deal.name}" "{money(deal.value)}" active deal.won
        slot

    page Pipeline at "/"
      each deal in deals by deal.id
        DealCard(deal)
          button "Remove" quiet do remove(deal.id)

A component is a named piece of interface. Its name starts with a capital letter, its parameters are typed, and it is used like a call. Whatever is indented under a use goes where the component says slot. A component sees its parameters and the app's state, never the names around the place it is used. The compiler writes every use out in full, so a component adds nothing to what the app does when it runs, and one given only fixed text becomes plain HTML. A component cannot use itself.

### Saved state

    saved state name = "You"
    saved state posts: [Post] = []

A saved state is kept on the device, in the browser's storage for the site, and read back on the next visit. What is read back is checked against the state's type first. If it does not fit, for instance because the app changed since, the starting value is used instead. Two tabs of the same app stay in step.

### Loading data

    load posts: [Post] from "https://example.com/posts?by={name.encoded()}"

A load fetches JSON from an address and checks it against the declared type. The name then holds four fields: loading (Bool), failed (Bool), error (String) and value (the data, empty until it arrives). Fields the type does not name are dropped. A missing field, or one of the wrong type, makes the load fail with a message that says where. The address may contain state, and the data is fetched again whenever the address changes. Only the newest request may answer. An empty address means there is nothing to load.

### Sending data

    action share() {
        send NewPost { text: draft } to "https://example.com/posts" then shared else failed
    }

    action shared(saved: Post) {
        posts.value = posts.value.add(saved)
        draft = ""
    }

    action failed(reason: String) {
        problem = reason
    }

Inside an action, send posts a value to an address as JSON. The action continues at once and the answer arrives later. Then names the action to run with the answer: if that action takes a value, the answer is checked against its type first, exactly as a load is. Else names the action to run if the request fails, with the reason as a String. When the server explains a refusal, the reason carries its words, as in "the server answered 401: Invalid login credentials". Both are optional.

Add as "PUT", as "PATCH" or as "DELETE" to change or remove. A send needs no value when there is nothing to send:

    send Count { likes: n } to "https://example.com/posts/{id}" as "PATCH"
    send to "https://example.com/posts/{id}" as "DELETE"

Only actions can send. A fn cannot, which keeps functions pure.

### Servers and headers

    server "https://api.example.com"
      header "apikey" "pk_live_123"
      header "Authorization" "Bearer {token}"

A server block names the headers that every load and send to that server carries. A header may contain state, and its value is worked out when the request is made, so a token stored at sign-in is used from then on. Loads ask again when a header changes. A header whose value is empty is left out. Headers are matched to requests by comparing addresses, never text, so they cannot travel to another site that merely looks alike. The address starts with https://, or with / for the app's own site.

Signing in is therefore one send that stores what comes back:

    action signIn() {
        send Login { email: email, password: password } to "https://api.example.com/login" then signedIn else refused
    }

    action signedIn(session: Session) {
        token = session.token
    }

Everything in an app, including any key written in it, can be read by whoever opens the app. Put only keys there that are meant to be public.

### The development data server

While an app is being built, bld dev gives it somewhere to keep shared data, with no setup. Under /data/ are named collections of JSON objects, kept in a file beside the app (app.data.json):

    GET    /data/posts        every post
    POST   /data/posts        add one, which is given the next id
    GET    /data/posts/3      one post
    PATCH  /data/posts/3      change some of its fields
    PUT    /data/posts/3      replace it
    DELETE /data/posts/3      remove it

It answers only on this computer, and it has no accounts and no rules about who may change what. It is for building. A live app points its addresses at a real server.

### Icons

    icon "star" active deal.starred
    button "New deal" icon "plus" do adding = true
    button "Remove" round quiet icon "trash" do remove(deal.id)
    page Deals at "/deals" icon "chart"

There are 58 built-in line icons: alert, arrow-down, arrow-left, arrow-right, arrow-up, bell, bookmark, calendar, captions, chart, chat, check, chevron-down, chevron-right, clock, copy, dollar, download, edit, expand, external, eye, filter, flag, globe, grid, heart, home, image, info, list, lock, logout, mail, menu, minus, moon, more, music, pause, play, plus, replay, search, send, settings, share, star, sun, tag, trash, upload, user, users, video, volume, volume-off, x. The name is fixed text, checked at build time. An icon takes the color and size of the text around it, and only the icons an app uses are shipped with it.

icon is an element of its own, and button, link, cta and page take one after the word icon. A round button shows only its icon, so its label becomes what screen readers say and what a pointer shows on hover. When an icon or its button is active, bell, bookmark, chat, flag, heart, moon, play and star are filled in.

### Layout

    app "Studio"
      layout sidebar

layout sidebar puts the app's name and its pages in a bar down the side, as in a desktop app. On a narrow screen the pages become a bar along the bottom, as in a phone app. layout top, the default, keeps them along the top.

### Tabs and tables

    tabs "Show" bind show
      option "All"
      option "Won"

    table "Name" "Value" ""
      each deal in shown by deal.id
        line "{deal.name}" "{deal.value}" active deal.won
          button "Remove" round quiet icon "trash" do remove(deal.id)

tabs fills a String state with the option that is on, like select, and needs two or more options with fixed text. The left and right arrow keys move between them.

table names its columns, up to eight, and each line under it is a row with one text for every column. Whatever is indented under a line goes in a last cell of its own, so give that column a name too, which may be empty. A line that does not have a cell for every column does not build. A wide table scrolls sideways inside its frame on a narrow screen.

### Dialogs

    state adding = false

    page Deals at "/"
      button "New deal" do adding = true

    dialog "New deal" bind adding
      input "Name" bind name
      button "Add" do add()

A dialog is a window over the page. It is open while its Bool state is true, and it sets the state to false when a person closes it with its close button, the Escape key or a click outside it. While it is open, the keyboard stays inside it and the page behind cannot be used. A dialog can sit inside a page, or outside every page, where all of them can open it.

On a phone a dialog is a sheet at the bottom of the screen. Its top edge can be pulled down to close it. There is nothing to write for this.

### Menus and messages

    menu "Your post" round plain icon "more"
      button "Edit" icon "edit" do edit(p)
      divider
      button "Delete" icon "trash" do drop(p)

A menu is a button that opens a list of what is under it. The arrow keys move through it, and Escape or a click elsewhere closes it.

    action drop(p: Post) {
        posts = posts.filter(x => x.id != p.id)
        toast "Post deleted" "Undo" do restore(p)
    }

toast shows a short message at the bottom of the page and takes it away again. A second text is a button, with the action it runs.

### Charts and progress

    chart "Plays by day" bars
      each d in days by d.name
        point "{d.name}" "{d.plays} plays" at d.plays

    progress "Goal" "{done} of {goal}" at done of goal

A chart is bars or a trend and holds point lines, each with a label, the value as text if it should read differently, and the value itself, an Int or a Float. It picks its own scale, always shows zero for bars, puts values below zero under the line, and shows the value under the pointer or a finger. The values are also there as a list for screen readers. progress is a bar for a part of a whole.

### Photos

    photo "Add a photo" bind picture

photo is a button that lets somebody choose a picture, or take one on a phone, and puts it in a String state, ready for image, avatar or a collection. The picture is made smaller in the browser first, to at most 1280 pixels and 300,000 characters. An empty text means there is none.

### Film and sound

    video "opening.mp4" "Opening night" poster "opening.jpg" captions "opening.vtt"
    video "{clip.address}" "{clip.title}" auto loop
    audio "breath.mp3" "Take a Breath" "Brett Raio" poster "breath.jpg"

video and audio take an address and a title, and audio also takes who it is by. The player is BOLD's own and looks the same in every browser: play, a line to move along, the time, sound, captions and full screen. On the keyboard, space or k plays and pauses, the left and right arrows move five seconds, up and down change the volume, m turns the sound off, c shows captions and f fills the screen. poster is the picture shown before it plays. A film with a poster fetches nothing until somebody presses play, so a page may hold many.

captions is the address of a WebVTT file, the format every captioning service writes. A film with speech should have them.

auto makes a video play by itself, without sound, while most of it is in view. Pressing it turns the sound on. It stays paused once a person pauses it, and it never starts for people who ask their device for less motion. loop starts again at the end.

One thing with sound plays at a time, a film stops when it is scrolled away, and a song goes on. Once its card is out of sight, on this page or another, a small bar holds it. The title, the name and the picture also show on a phone's lock screen, where the browser offers that.

### Pictures together

    gallery 4
      each p in album by p.id
        image "{p.address}" "{p.about}"

A gallery lays out its image lines in one frame without gaps, whatever their number and shape. A number says how many to show at most, and the last one then says how many more there are. Pressing a picture makes it fill the screen, with the text that describes it under it. The arrow keys or a swipe go to the next one, and Escape, a pull down or the close button goes back. The text that describes a picture is also what a screen reader says, so write what is in it.

### Finding things

    search "Search" "Search people and posts"
      each p in people by p.id
        result "{p.name}" "{p.handle}" goto Person(p.id)
          avatar "{p.name}" "{p.photo}"
      result "New post" icon "plus" do writing = true

A search outside every page puts a button in the navigation and opens with Command and K, or Control and K. The first text is on the button. The second, if there is one, is where people type. Every page in the navigation is in it already. Each result line adds something to find, with a detail under its name, an icon or what is indented under it in front, and goto or do for what happens when it is chosen. What a person types may be parts of words, in any order, with or without accents. A search can also sit in a page, where it holds only its own results.

It looks through the results the app has, up to forty at a time. It does not ask a server.

### Reaching the end

    each p in feed.value by p.id
      Post(p)
    reached do more feed

reached runs an action or one statement when a person scrolls to it, a little before it comes into view, so a feed grows by itself. While it stays in view it runs again every second and a half, until what it brings in fills the screen.

### Apps that install

    app "BOLD Stage" "Films, songs and pictures." icon "star" installable

Without anything more, a person can put an installable app on the home screen of a phone or among the programs of a computer. It opens in a window of its own, with its own icon: the drawing after icon, or the first letter of its name, in the colors of the theme. icon alone gives the app that picture in the browser's tab.

An installable app opens without a connection. It shows the page, the pictures seen before and the data that was last there, from load and from shared. With a connection it also starts from that data, so it is there at once, and is brought up to date a moment later. What is kept belongs to the person who is signed in, and signing out deletes it. What a load brings is not kept if its request carries headers, because those say who is asking. Changes need a connection: one made without it is taken back, with a message.

`bld build` writes six small files next to index.html for this: publish the whole folder. A page with nothing beside it works as before but cannot be installed. A newer build replaces the kept one the next time the app is opened with a connection. While you try an app out with `bld dev` or in the Playground it keeps nothing.

    if canInstall
      button "Get the app" icon "download" do installApp()

canInstall is true while this device can install the app and has not, and installApp() asks the person. On an iPhone, where a page may not ask, it says where to press instead.

### Time and keys

    state clock = now()
    every 1 minute do clock = now()
    key "n" do adding = true

every runs an action or one assignment again and again, from 1 second to 24 hours apart, while the page is being looked at. key does so when a key is pressed: a letter, a digit, a sign, space, enter, escape, up, down, left or right, with "mod+" in front for Command on a Mac and Control elsewhere. A plain key does nothing while somebody is typing or a dialog or menu is open.

now() is the time in milliseconds, for actions and for the starting value of a state. date(ms) and time(ms) give it as text in the reader's own language and time zone, and ago(then, clock) gives a text such as "5 min ago".

### Motion

Content that appears because of something a person just did eases in, and up to a dozen rows that leave a list ease out before they are removed. In a list of up to 60 rows with by, rows that change place glide from where they were to where they belong, whether the list was sorted, filtered, added to or shortened. Large changes are applied at once. People who ask their device for less motion get none.

    card "How it began" "In a garage, in winter." reveal

reveal brings an element in with a small rise the first time a person scrolls to it. Several that arrive together come one after another. It cannot be combined with as, which moves the same element in its own way.

### Themes

    app "My App"
      theme midnight
        accent "#8b7cff"
        radius 16
        font "Georgia"

Lines under theme each change one thing: background, panel, text, muted and accent take a color, radius takes the corner radius of cards in pixels (0 to 40), and font takes a font name. Colors that were changed are measured at build time: text needs a contrast of 4.5 against the background and the panel, and muted and accent text need 3. A theme that would be hard to read does not build.

    app "My App"
      theme midnight and light

Two themes, one dark and one light, follow the device. Only the accent, radius and font may be changed for both. The built-in saved state look holds "Auto", "Light" or "Dark", so this lets people choose:

    tabs "Look" bind look
      option "Auto"
      option "Light"
      option "Dark"

### Accounts

    base "bb_pk_yourapp_..."

    page Home at "/"
      if account.signedIn
        text "Hello, {account.name}"
        button "Sign out" quiet do signOut()
      else
        SignIn()

base connects an app to a BOLD Base database, from BOLD Studios, by its publishable key. While you build, write `base "dev"`: bld dev, the Playground and BOLD Code then use a stand-in on your own computer, which answers the way BOLD Base does. A build for the web needs the real key. A secret key, bb_sk_, is refused, because everything in an app can be read by whoever opens it.

account is always there: signedIn, busy, confirmed, needsCode and newPassword are Bool, and id, name, email, photo, error and notice are String. SignIn() is a ready-made form for signing in, creating an account and replacing a forgotten password. To make your own, use the actions it is made of: signIn(email, password), signUp(name, email, password), signOut(), resetPassword(email), enterCode(code), newPassword(word), changePassword(old, new) and rename(name). People stay signed in between visits, and tabs stay in step.

    base "bb_pk_yourapp_..."
      one "your-client-id"

one adds "Continue with BOLD One" to SignIn(), and the action signInWithBoldOne(). With the word only after it, BOLD One is the one way in. BOLD One has to know the app and its exact address first.

### Shared data

    struct Post {
        id: String
        owner: String
        created: Int
        text: String
    }

    collection posts of Post
      read everyone
      write members

    shared feed from posts take 30

A collection is data that everyone who uses the app shares. read says who may see it: everyone, members (anybody signed in) or owner. write says who may add to it: everyone or members. Without those lines it is members for both. Only the owner of an item can change or remove it, and the server sees to that, not the app. Four fields are filled in by BOLD Base if the struct has them: id and owner (String), created and changed (Int, in milliseconds). An item may hold up to 64 KB, or 500 KB if the collection has a photos line.

shared reads a collection. After from come where, with fields that must equal something, joined by &&; mine, for the person's own items; take, for how many (50 if left out); oldest, to start with the oldest; and every, for how often to look for news (20 seconds if left out, 2 at the least). It holds loading, failed, error, value (the items), total (how many there are in all) and more (whether there are more to show). It asks again when a value in its where changes, when somebody signs in or out, and when the app is looked at again.

    action share() {
        add Post { text: draft } to posts
        draft = ""
    }

    action edit(p: Post) {
        change p in posts
    }

    action drop(p: Post) {
        remove p from posts
    }

add, change and remove show at once. If the server refuses, the change is taken back and a message says why. then and else name actions to run instead, as with send. The fields BOLD Base fills in may be left out after add. `more feed` shows the next items.

To publish, put the publishable key in the app and set up its collections once, and again when they change:

    BOLD_BASE_SECRET=bb_sk_... bld base push app.bold --site https://your.site

bld base app.bold lists them without changing anything. --site tells BOLD Base where the links in its emails should lead.

What this does not do: news arrives by asking, not by a live connection. There is no way to count or add up a whole collection beyond its total, or to search inside text. Files other than photos have no place to go.

### Safety

All text is escaped. Link and image addresses may be web, mail, phone or relative addresses, and anything else is refused at build time or replaced when it only becomes known in the browser. In the browser an Int is exact up to 2^53 and going past it is an error.

## Compiler architecture

The bld compiler is implemented in Rust across four phases, one module per phase: the lexer (src/lexer/) tokenizes .bold streams; the parser (src/parser/) builds the abstract syntax tree and validates brace-enclosed block structure; the type checker (src/typechecker/) enforces every rule above and produces a fully resolved program (src/ir.rs); code generation (src/codegen/) turns that into bytecode for the bld virtual machine or into JavaScript. The app layer (src/app/) adds the interface: it works out which state every piece of the page depends on and writes the exact DOM update for each, with no framework in the output. The same compiler, built to WebAssembly, runs the Playground. Development commands: `cargo build --release` builds the compiler, `cargo test` runs the suite, `./target/release/bld run examples/hello.bold` runs a program.

## Reserved words

Core layer: fn, let, mut, struct, import, if, else, for, in, while, return, true, false. App layer words have meaning only at the start of a line or after an element, so they stay free for your own names: app, theme, server, header, page, at, data, item, from, goto, state, saved, derive, load, action, send, to, as, then, secret, component, slot, each, by, do, bind, active, disabled, quiet, small, strong, center, spread, end, tight, top, round, icon, layout, column, avatar, badge, divider, select, option, tabs, table, line, dialog, hero, title, subtitle, heading, text, button, link, section, grid, card, row, stat, list, cta, verse, image, spacer, input, area, check, base, one, only, collection, of, read, write, photos, shared, where, mine, take, oldest, every, key, add, change, remove, in, more, toast, menu, chart, bars, trend, point, progress, photo, skeleton, plain, bright, narrow, back, video, audio, poster, captions, auto, loop, gallery, search, result, reached, reveal, installable.

## Versioning

Semantic versioning. Programs that compile clean under 1.x compile clean under every later 1.x. Planned for 1.x: your own methods on structs, optional values, maps, and native binary output via bld build.

### Added in 1.6

video and audio with BOLD's own player, gallery, search with result, reached, reveal, dialogs that are sheets on a phone, installable with canInstall and installApp(), an icon for the app, and five icons: captions, expand, replay, volume and volume-off. A word after the name of the app that meant nothing used to be passed over and is now a mistake.

### Added in 1.5

Apps and programs in several files, pages with values in their address, goto as an action and goto back, as for shared motion, accounts and shared data on BOLD Base, menu, toast, chart, progress, photo, skeleton, every, key, now, date, time and ago, two themes that follow the device, and the words plain, bright and narrow. Three things that 1.4 accepted now stop the build, each because 1.4 was silently wrong: a line indented under a state, an action or a struct, which was added to whatever came before it; text that runs on to the next line because its quote is missing; and `let mut`, which has its own message. Initials in an avatar now have a color that belongs to the name.

### Added in 1.4

Rules for lists (filter, map, sortBy, any, all, count, sum) with reversed() and take(), the icons, layout sidebar, tabs, table with line, dialog, round buttons, and rows that glide when they change place. Nothing that compiled under 1.3 changes meaning.

### Added in 1.3

Send with then and else, server blocks with headers, secret inputs, readable reasons when a server refuses, the data server inside bld dev, and exit motion for rows that leave. Nothing that compiled under 1.2 changes meaning, except that a statement starting with the word send followed by a value is now a send.

### Added in 1.2

Components with slots, saved state, load, custom themes with contrast checks, the elements column, avatar, badge, divider and select, the layout words, encoded(), bld lsp, and the VS Code extension in editors/vscode. Nothing that compiled under 1.1 changes meaning.

### Changed in 1.1

Added: lists, text with values inside, built-in methods, for over lists, field and item assignment, live state in apps, bld build and bld dev. Four things that 1.0 accepted now behave differently, each because 1.0 was silently wrong: `{name}` inside text is a value (write `\{` for a plain brace); a value after return must be on the same line; Int overflow stops the program instead of wrapping; and mistakes 1.0 skipped or only warned about, such as an unknown element, a missing data name or an unknown import, stop the build.

Designed and Developed by BOLD Studios.
