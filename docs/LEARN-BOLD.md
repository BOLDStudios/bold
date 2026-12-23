# Learn BOLD

The official beginner's course for BOLD, the in-house programming language of BOLD Ventures. No prior coding experience required. By the end you will have written real programs in the core language and shipped a complete web app with the app layer.

## Why BOLD is easy to learn

BOLD is built on one conviction: code should read like intent. The core language uses a handful of plain keywords (fn for function, let for a value, mut for a value that changes) and the compiler catches your mistakes before the program ever runs, with error messages that tell you exactly what to fix and how.

## Part One: The Core Language

### Lesson 1: Hello, World (2 minutes)

Create a file called hello.bold:

    import system

    fn main() {
        system.print("Hello, World!")
    }

Run it: `bld run hello.bold`

Three ideas in five lines. import brings in a module. fn main() is where every program starts. system.print puts words on the screen.

### Lesson 2: Values that hold still, values that move (4 minutes)

    import system

    fn main() {
        let name = "Brett"          // let means this never changes
        mut score: Int = 0          // mut means this can change
        score = score + 10
        system.print(name)
        system.print(score)
    }

Try reassigning name and run it. The compiler stops you:

    type error: name is immutable (declared with let). Declare it with mut to allow reassignment

That is BOLD protecting you. Most bugs in software are things changing that were not supposed to change. In BOLD, nothing changes unless you said mut out loud.

### Lesson 3: Decisions (4 minutes)

    import system

    fn main() {
        let systemLoad = 85
        if systemLoad > 90 {
            system.print("Critical Overhead")
        } else if systemLoad > 70 {
            system.print("Warning Balance")
        } else {
            system.print("System Nominal")
        }
    }

No parentheses needed around the condition. Braces always required. Read it like English: if the load is over 90, say this, else if over 70, say that.

### Lesson 4: Repetition (3 minutes)

    import system

    fn main() {
        mut total = 0
        for i in 0..5 {
            total = total + i
        }
        system.print(total)    // prints 10
    }

0..5 means 0, 1, 2, 3, 4, up to but not including 5. There is also while, for loops that run until a condition turns false.

### Lesson 5: Functions, the verbs of your program (5 minutes)

    import system

    fn double(n: Int) -> Int {
        return n * 2
    }

    fn main() {
        system.print(double(21))    // prints 42
    }

Parameters declare their types. The arrow declares what comes back. If your function promises to return an Int, the compiler proves it returns one on every path, or it refuses to build. No surprises at runtime.

### Lesson 6: Structs, the nouns of your program (5 minutes)

    import system

    struct Developer {
        name: String
        experienceYears: Int
        isActive: Bool
    }

    fn calculateBonus(dev: Developer, rating: Float) -> Float {
        if dev.experienceYears > 5 {
            return rating * 1500.00
        }
        return rating * 500.00
    }

    fn main() {
        let senior = Developer { name: "Andras", experienceYears: 8, isActive: true }
        system.print(calculateBonus(senior, 4.5))
    }

A struct groups related facts into one shape. Every field is typed, every literal must fill every field, and dot notation reads the values back.

### Lesson 7: Strict typing is a feature (2 minutes)

Try this: `let x = 1 + 2.5`

    type error: cannot add Int and Float. BOLD is strictly typed and does not convert implicitly

Other languages guess what you meant and guess wrong at 2am in production. BOLD asks you to say what you mean. It is the Proverbs 22:29 of language design: skilled work, done deliberately.

### Lesson 8: Lists and text (5 minutes)

    import system

    fn main() {
        mut songs = ["Revival", "Glory"]
        songs = songs.add("Anthem")
        for song, i in songs {
            system.print("{(i + 1)}. {song}")
        }
        system.print("{songs.length()} songs in all")
    }

Square brackets make a list, and every item in it has the same type. Braces inside text drop a value right where you want to read it.

### Lesson 9: Ask a list a question (4 minutes)

    import system

    struct Song {
        title: String
        plays: Int
        live: Bool
    }

    fn main() {
        let songs = [
            Song { title: "Revival", plays: 1200, live: true },
            Song { title: "Glory", plays: 5400, live: false },
            Song { title: "Anthem", plays: 800, live: true }
        ]
        let live = songs.filter(s => s.live)
        let top = songs.sortBy(s => -s.plays).take(2)
        system.print("{live.length()} live, {songs.sum(s => s.plays)} plays in all")
        system.print(top.map(s => s.title).join(", "))
    }

Read `s => s.live` as "for a song s, is it live". filter keeps the items that pass, map turns each item into something else, sortBy puts them in order, and sum, count, any and all boil the list down to one answer. They chain, so a question reads left to right the way you would say it.

## Part Two: The App Layer

The app layer is the part of BOLD that describes user interfaces. Where the core language uses braces and functions, the app layer reads like an outline:

    app "My First App"
      theme gold

    page Home at "/"
      hero
        title "Welcome"
        subtitle "Built with BOLD."
        button "About" goto About

    page About at "/about"
      heading "About"
      text "I build things with BOLD."

Run `bld build app.bold` and you get a finished, deployable, beautifully designed web app: routing, responsive layout, and the BOLD design system included. While you work, run `bld dev app.bold` instead and the page reloads every time you save.

### Bring it to life

    app "Prayer List"

    struct Prayer {
        id: Int
        text: String
        answered: Bool
    }

    state prayers: [Prayer] = []
    state draft = ""
    derive ready = draft.trim() != ""

    action add() {
        if !ready { return }
        prayers = prayers.add(Prayer { id: prayers.length(), text: draft.trim(), answered: false })
        draft = ""
    }

    page Home at "/"
      heading "{prayers.length()} on the list"
      row
        input "Add a prayer" bind draft do add()
        button "Add" disabled !ready do add()
      if prayers.length() == 0
        text "Nothing here yet."
      else
        list
          each prayer, i in prayers by prayer.id
            item "{prayer.text}" active prayer.answered
              check "Answered" bind prayers[i].answered

Four new words carry all of it. A state can change. A derive follows from other values. An action is where change happens. And each repeats what is under it for every item. You never tell the page to update. It is simply right.

### Name a piece once

    app "Team"

    struct Member {
        name: String
        role: String
    }

    state team = [Member { name: "Andras Kovacs", role: "Engineering" }, Member { name: "Grace Chapel", role: "Worship" }]

    component MemberCard(m: Member)
      card
        row top
          avatar "{m.name}"
          column tight
            text "{m.name}" strong
            text "{m.role}" small
            slot

    page Home at "/"
      each m in team
        MemberCard(m)
          badge "Team"

A component is a piece of interface with a name. Say what it needs in the parentheses, use it like a function, and whatever you indent under it lands where it says slot. Build your own vocabulary once and every page reads like plain intent.

### Keep it, and load it

    app "Notes"

    struct Verse {
        reference: String
        text: String
    }

    saved state note = ""
    load verses: [Verse] from "https://example.com/verses.json"

    page Home at "/"
      area "Write a note" bind note
      if verses.loading
        text "Loading..."
      else if verses.failed
        text "Could not load: {verses.error}"
      else
        each v in verses.value
          verse "{v.text}" "{v.reference}"

A saved state is still there the next time the app is opened on that device. A load fetches data from a server and checks that it has exactly the shape you declared before any of it reaches the page, so a surprise from the server becomes a clear message instead of a broken screen.

### Send it

    app "Guestbook"

    struct Entry {
        id: Int
        text: String
    }

    struct NewEntry {
        text: String
    }

    state draft = ""
    state problem = ""
    load entries: [Entry] from "/data/entries"

    action sign() {
        send NewEntry { text: draft } to "/data/entries" then signed else failed
    }

    action signed(saved: Entry) {
        entries.value = entries.value.add(saved)
        draft = ""
    }

    action failed(reason: String) {
        problem = reason
    }

    page Home at "/"
      input "Leave a note" bind draft do sign()
      text "{problem}" small
      each e in entries.value by e.id
        text "{e.text}"

An action can send a value to a server. When the answer comes back, the action you named after then runs with it, and if something goes wrong the one after else runs with the reason in plain words. Run this with `bld dev` and it works at once, because bld dev gives every app a small data server under /data/ to build against. Open it in two browsers and each sees what the other wrote.

### Shape it like an app

    app "Studio"
      layout sidebar

    struct Contact {
        id: Int
        name: String
        email: String
    }

    state contacts = [Contact { id: 1, name: "Maya Okafor", email: "maya@harbor.church" }]
    state adding = false
    state name = ""
    state email = ""

    action add() {
        contacts = contacts.add(Contact { id: contacts.length() + 1, name: name, email: email })
        name = ""
        email = ""
        adding = false
    }

    page People at "/" icon "users"
      row spread
        heading "People"
        button "New contact" icon "plus" do adding = true
      table "Name" "Email"
        each c in contacts.sortBy(c => c.name.lower()) by c.id
          line "{c.name}" "{c.email}"

    page Settings at "/settings" icon "settings"
      text "Nothing to set yet."

    dialog "New contact" bind adding
      input "Name" bind name
      input "Email" bind email do add()
      button "Add" icon "check" do add()

`layout sidebar` gives the app a bar down the side with a line for every page, and on a phone a bar along the bottom. There are 53 icons to name, and the compiler knows them all, so a misspelled one is caught before the page is built. A dialog is open while its state is true. Add a contact and watch the rows glide apart to make room.

### Give it accounts and a shared feed

    app "Prayer Wall"
      theme midnight and light

    base "dev"

    struct Prayer {
        id: String
        owner: String
        created: Int
        name: String
        text: String
    }

    collection prayers of Prayer
      read everyone
      write members

    shared wall from prayers take 30

    state draft = ""

    action ask() {
        if draft.trim() == "" { return }
        add Prayer { name: account.name, text: draft.trim() } to prayers
        draft = ""
    }

    action drop(p: Prayer) {
        remove p from prayers
        toast "Removed" "Undo" do restore(p)
    }

    action restore(p: Prayer) {
        add p to prayers
    }

    page Home at "/" icon "heart" narrow
      heading "Prayer Wall"
      if account.signedIn
        row
          input "How can we pray?" bind draft do ask()
          button "Ask" icon "send" disabled draft.trim() == "" do ask()
      else
        card
          SignIn()
      each p in wall.value by p.id
        card goto One(p.id) as "prayer-{p.id}"
          row spread
            text "{p.name}" strong
            if p.owner == account.id
              button "Remove" round plain small icon "trash" do drop(p)
          text "{p.text}" bright

    page One(id: String) at "/prayer/{id}" narrow
      button "Back" plain icon "arrow-left" goto back
      each p in wall.value.filter(p => p.id == id) by p.id
        card as "prayer-{p.id}"
          text "{p.name}" strong
          text "{p.text}" bright

This is a complete app that people can sign in to. Run it with `bld dev`, open it in two browsers, and make an account in each: what one adds, the other sees a few seconds later. SignIn() is a form you get for free. collection says what is kept and who may read and add. BOLD Base, the service underneath, fills in the id, the owner and the time by itself, so nobody can write in somebody else's name, and only the owner can remove an item.

The second page has a value in its address, so every prayer has its own link to share. Press a card and it moves to its place on the next page, because both say `as "prayer-{p.id}"`.

While you build, `base "dev"` keeps everything on your own computer. To open it to the world, make a database at boldstudios.io/base, put its publishable key in place of dev, run `bld base push`, and publish what `bld build` makes.

### Put it on a phone

    app "My Album" "Songs and pictures from the road." icon "music" installable

    page Home at "/" icon "home"
      heading "Tonight"
      audio "breath.mp3" "Take a Breath" "Brett Raio" poster "breath.jpg"
      video "opening.mp4" "Opening night" poster "opening.jpg" captions "opening.vtt"
      gallery 4 reveal
        image "one.jpg" "The hall, an hour before doors"
        image "two.jpg" "Sound check"
        image "three.jpg" "The first song"
        image "four.jpg" "Outside, after"
      if canInstall
        button "Get the app" icon "download" do installApp()

    page Dates at "/dates" icon "calendar"
      text "Berlin, 4 January"

    search "Search" "Search this album"
      result "Take a Breath" "Song" icon "music" goto Home
      result "Berlin" "4 January" icon "calendar" goto Dates

One word, installable, makes this an app for a phone or a computer. It gets an icon, a window of its own, and it opens without a connection. The player, the pictures that fill the screen and the search that opens with Command and K are each one line. Put your own files next to the page, run `bld build`, and publish the folder it makes.

### Split it up

    import "cards.bold"
    import "pages/settings.bold"

When an app grows, move parts of it to other files and import them. Mistakes are always reported in the file they are in.

### Make it yours

    app "My Brand"
      theme midnight and light
        accent "#8b7cff"
        radius 16

    page Home at "/"
      heading "Same language, your look"

Start from a theme and change its colors, its corners and its font. Name a dark and a light one, and the app follows the device. The compiler measures the contrast of what you choose and will not build a page people cannot read.

The playground teaches every element interactively, from grids and cards to stats, data blocks, and the verse element that sets Scripture apart with honor.

## Ship something

The fastest way to learn a language is to say something true in it. Rebuild a tool you use daily as a .bold program, then `bld check` until it compiles clean, then `bld run`. Read BOLD-SPEC.md when you want the whole map.

Designed and Developed by BOLD Studios.
