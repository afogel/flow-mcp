# Changelog

## [2.19.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.18.0...v2.19.0) (2026-12-17)


### Features

* add Agent modes, Agent wait, media lookup, and style packs ([9b0e548](https://github.com/ByteLandTechnology/flow-mcp/commit/9b0e548f983ff46c716ecc4e5e1d4157cf19c11d))


### Bug Fixes

* **flow:** refuse a save_as path that names no file ([6c4cb7f](https://github.com/ByteLandTechnology/flow-mcp/commit/6c4cb7fd4a488b995ecace184cce9bd04583873d))
* keep flow_download files in the downloads folder ([081d68f](https://github.com/ByteLandTechnology/flow-mcp/commit/081d68f27f1613bc3cfad99c261e40d8613a36f8))

## [2.18.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.17.1...v2.18.0) (2026-12-17)


### Features

* **flow:** support Flow front end build 20261214.08_p0 ([ecfb4bd](https://github.com/ByteLandTechnology/flow-mcp/commit/ecfb4bd11b0ba8950dae2f87f5e63cc8ad3885a8))
* **flow:** support Flow front end build 20261215.16_p0 ([#108](https://github.com/ByteLandTechnology/flow-mcp/issues/108)) ([d85b4c7](https://github.com/ByteLandTechnology/flow-mcp/commit/d85b4c722ef31408b25b98f773293b134b0047dc))


### Bug Fixes

* **flow:** keep the Projects tab during the home page walkthrough ([1e5b50a](https://github.com/ByteLandTechnology/flow-mcp/commit/1e5b50ac3fcafe1a6cd26739b838044f1a581b45))
* **flow:** read the character editor class nv on build 20261214.08_p0 ([b9e6a97](https://github.com/ByteLandTechnology/flow-mcp/commit/b9e6a97b8dc985c07b4abeb1f932d181ff8980be))
* **flow:** read the tile query and mutator of build 20261214.08_p0 ([6db9185](https://github.com/ByteLandTechnology/flow-mcp/commit/6db9185401e7d9783d191b790c24d2ff14f5028f))

## [2.17.1](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.17.0...v2.17.1) (2026-12-16)


### Bug Fixes

* **flow:** keep the page rendering in a minimized window ([79026b7](https://github.com/ByteLandTechnology/flow-mcp/commit/79026b74bb35885f002a5bf733d6cec5edd21710))

## [2.17.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.16.0...v2.17.0) (2026-12-15)


### Features

* **flow:** support Flow front end build 20261213.08_p0 ([49cebe0](https://github.com/ByteLandTechnology/flow-mcp/commit/49cebe0b06f3572515285b55310e083bbdd57456))


### Bug Fixes

* **flow:** open the Projects tab before reading the project grid ([d091239](https://github.com/ByteLandTechnology/flow-mcp/commit/d091239838278362f8af2f14b62034921ab54557))
* **flow:** read the Agent transport from ua on build 20261213.08_p0 ([9799434](https://github.com/ByteLandTechnology/flow-mcp/commit/979943456282f83de0365adf7ad76be4ec5dfe6a))
* **flow:** read the credits service from lv on build 20261213.08_p0 ([93045cc](https://github.com/ByteLandTechnology/flow-mcp/commit/93045cc65c458de1c660801110c0725f930d518c))

## [2.16.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.15.0...v2.16.0) (2026-12-14)


### Features

* **flow:** support Flow front end build 20261210.17_p4 ([3f0b584](https://github.com/ByteLandTechnology/flow-mcp/commit/3f0b5840044dea3768fad78c398e58d54c510429))


### Bug Fixes

* **flow:** keep the idle block for unknown results and allow re-login ([bfcd981](https://github.com/ByteLandTechnology/flow-mcp/commit/bfcd981c04cbc629b79a7f8240eb91797e28ada5))
* **flow:** reuse the Flow landing route helper for the restored route ([7fdcfbb](https://github.com/ByteLandTechnology/flow-mcp/commit/7fdcfbbec662a0a107415024965176275b1aa9dc))

## [2.15.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.14.2...v2.15.0) (2026-12-14)


### Features

* **flow:** park idle Flow pages and release memory ([3e3f14e](https://github.com/ByteLandTechnology/flow-mcp/commit/3e3f14ee67450fa0af5584e5b9c688411b7293c2))


### Bug Fixes

* **flow:** block parking while file cleanup is unconfirmed ([43fbd51](https://github.com/ByteLandTechnology/flow-mcp/commit/43fbd51bdb6c19e616def2fcf9376391ed82ebb4))
* **flow:** expire automation tokens per file input ([c08cfee](https://github.com/ByteLandTechnology/flow-mcp/commit/c08cfeea33a7577a4b53a35aeb53108a3d443fc6))
* **flow:** guard file selection and mutation outcomes ([902018f](https://github.com/ByteLandTechnology/flow-mcp/commit/902018ff723cb588de3b4ac66b92da1fd6229315))
* **flow:** isolate file guard and voice cleanup ([5706e57](https://github.com/ByteLandTechnology/flow-mcp/commit/5706e5749d40003f326cb578422a2c870f76db61))
* **flow:** keep idle parking working after a job and during calls ([310934c](https://github.com/ByteLandTechnology/flow-mcp/commit/310934c30e3adff88e0b37d92ee8d0eca765d9ca))
* **flow:** keep parking blocked after unconfirmed file cleanup ([ce078e1](https://github.com/ByteLandTechnology/flow-mcp/commit/ce078e176271e3fa88c1c99ec1911f9ba6277d00))
* **flow:** keep pin and wake integrity when parking ([3bae850](https://github.com/ByteLandTechnology/flow-mcp/commit/3bae8502621942221c02a77b16cf9ebc42d36e37))
* **flow:** scope file guard and unresolved outcomes ([0690f6b](https://github.com/ByteLandTechnology/flow-mcp/commit/0690f6bd4e5f2091ce3587e2087724d2ec2c19ac))
* **flow:** stop a character look job when the prompt is not written ([774081b](https://github.com/ByteLandTechnology/flow-mcp/commit/774081b02da5168ab8438e00322ea623cffd6edd))
* **flow:** wait for the project data in flow_status after a wake ([35b4c54](https://github.com/ByteLandTechnology/flow-mcp/commit/35b4c54e42bf0e94bdb1156a6568a2e0465acce9))

## [2.14.2](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.14.1...v2.14.2) (2026-12-13)


### Bug Fixes

* **flow:** accept a null action in the tools that read it as an enum ([b28e23b](https://github.com/ByteLandTechnology/flow-mcp/commit/b28e23b1002c976bf7e48fa5e4ddb427a7e3c9eb))
* **flow:** count only tiles with a URL when the tile check passes ([e3bfb24](https://github.com/ByteLandTechnology/flow-mcp/commit/e3bfb2419c1a3897e7615260fd08c4a5f51cdfdb))
* **flow:** do not report a new job result as an unreadable tile ([bef3922](https://github.com/ByteLandTechnology/flow-mcp/commit/bef3922479388bd17f28a6041a35803021c05e5e))

## [2.14.1](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.14.0...v2.14.1) (2026-12-13)


### Bug Fixes

* **flow:** accept a CDP reply of up to 64 MiB ([f12b13e](https://github.com/ByteLandTechnology/flow-mcp/commit/f12b13e805fe87c5110db432f21d03dd2378d4b7))
* **flow:** check the build in the page before a project write ([b5cfd33](https://github.com/ByteLandTechnology/flow-mcp/commit/b5cfd33753a4170c10646b1223fe4aac3cd3618c))
* **flow:** compare the full prompt after the write ([bf4dab4](https://github.com/ByteLandTechnology/flow-mcp/commit/bf4dab45ebf2da17dfd94310e25d3606b6071597))
* **flow:** keep the queue worker alive after a job panic ([f87393b](https://github.com/ByteLandTechnology/flow-mcp/commit/f87393bd05f8e19173b062dae3258b9fda9b41f4))
* **flow:** limit each download read, not the full transfer ([4548503](https://github.com/ByteLandTechnology/flow-mcp/commit/45485036500a090955d4ecbf2a90fb82512541eb))
* **flow:** read the prompt ingredients by the names of each build ([c5b6c21](https://github.com/ByteLandTechnology/flow-mcp/commit/c5b6c211d438bd8755994ed2f481fce2e6c21206))
* **flow:** report a page load that fails ([f5faed6](https://github.com/ByteLandTechnology/flow-mcp/commit/f5faed65dafe06a22d624318f650fd3f18d04e5c))
* **flow:** report failures that the code ignored ([30be3f3](https://github.com/ByteLandTechnology/flow-mcp/commit/30be3f39c07a0f7c1741d32c0ef389a91a53940d))
* **flow:** select the image aspect ratio through its menu ([68e119e](https://github.com/ByteLandTechnology/flow-mcp/commit/68e119e320379a5a99b72a08d72b5a9dbc8f56fa))
* **flow:** show the full cause of each tool and job error ([396502c](https://github.com/ByteLandTechnology/flow-mcp/commit/396502c7dcb905a78fb30737155822bcdcc53817))
* **flow:** show the setting statuses in the job progress ([366d643](https://github.com/ByteLandTechnology/flow-mcp/commit/366d6437350f7f80411fd992cd7ff787def04c25))
* give the pending answer when the inline time limit ends ([9f1c037](https://github.com/ByteLandTechnology/flow-mcp/commit/9f1c03742bcb65c88c1e96ec003344d0a3c2aa42))
* keep a result that arrives at the inline time limit ([0c4e2ac](https://github.com/ByteLandTechnology/flow-mcp/commit/0c4e2ac53e02a4071e2ffa94c0945907b6e0098f))
* keep the result of a tool call that continues ([d863e8e](https://github.com/ByteLandTechnology/flow-mcp/commit/d863e8ee0a9a87eace00cb2a159e3bb09c0be874))
* refuse an ambiguous match in operations that change data ([13969d4](https://github.com/ByteLandTechnology/flow-mcp/commit/13969d4dbd0c575e9a81ab7d45f3b27086e50527))
* refuse each write on a front-end build that is not verified ([16bddd9](https://github.com/ByteLandTechnology/flow-mcp/commit/16bddd9c6484a0ce88a02c81328356172e2d3a13))
* show why the front-end pin did not pin a page ([6295c9d](https://github.com/ByteLandTechnology/flow-mcp/commit/6295c9d6362a3b5ca8c4a5402b0731f7e244c5df))
* stop a job that has wrong settings or a wrong project ([dbbe744](https://github.com/ByteLandTechnology/flow-mcp/commit/dbbe744495f4341841450f491df086da12d73842))
* use the system proxy for direct downloads ([cca5015](https://github.com/ByteLandTechnology/flow-mcp/commit/cca5015816c086890ec670e74c1df9c955170eeb))

## [2.14.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.13.0...v2.14.0) (2026-12-12)


### Features

* **flow:** support Flow front end build 20261210.17_p3 ([f13d90f](https://github.com/ByteLandTechnology/flow-mcp/commit/f13d90fec1195e5ffb1558a13d6596d978e918be))


### Bug Fixes

* **flow:** read Agent sessions of build 20261210.17_p3 ([074f263](https://github.com/ByteLandTechnology/flow-mcp/commit/074f263d6b809cea589a1f1f83d653f134208baa))
* **flow:** set the Agent busy field of build 20261210.17_p3 ([e8217cf](https://github.com/ByteLandTechnology/flow-mcp/commit/e8217cff42d0e5cf665db413ca72be457e281081))
* **flow:** stop calling page methods to find the prompt box ([a854ac2](https://github.com/ByteLandTechnology/flow-mcp/commit/a854ac2e597b373db90bc4912d9d9900642a4ab1))

## [2.13.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.12.0...v2.13.0) (2026-12-11)


### Features

* pin pages to a saved verified front-end build ([ac230ca](https://github.com/ByteLandTechnology/flow-mcp/commit/ac230ca509cbccf832dcb9b87a57766c9c38251c))
* report front-end drift in the run summary and an issue ([#77](https://github.com/ByteLandTechnology/flow-mcp/issues/77)) ([e50c945](https://github.com/ByteLandTechnology/flow-mcp/commit/e50c945dea3ab54e8df654e7ef56c78f0100e4eb))


### Bug Fixes

* **flow:** keep the pin state for each page and replace addresses once ([5a3e9d9](https://github.com/ByteLandTechnology/flow-mcp/commit/5a3e9d999cf3cd851bff0d1636826b9406e0a5dd))

## [2.12.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.11.1...v2.12.0) (2026-12-10)


### Features

* keep the project model unless flow_generate sets one ([70b9500](https://github.com/ByteLandTechnology/flow-mcp/commit/70b95009dbfff34ab31efaea5299686fa75351b5))
* support Flow front end build 20261208.18_p0 ([e855607](https://github.com/ByteLandTechnology/flow-mcp/commit/e855607a252a2bd4febc40f391bf593cd8516671))

## [2.11.1](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.11.0...v2.11.1) (2026-12-09)


### Bug Fixes

* **build:** update serde to replace the yanked 1.0.229 ([d359983](https://github.com/ByteLandTechnology/flow-mcp/commit/d3599833633aca20baa325d45463610cc9b933bd))

## [2.11.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.10.0...v2.11.0) (2026-12-09)


### Features

* support Flow front end build 20261207.16_p1 ([9582f3e](https://github.com/ByteLandTechnology/flow-mcp/commit/9582f3ec0770aac55f95fc407868d8b9bd5a1ad3))


### Bug Fixes

* **flow:** open the edit prompt on the image editor page ([591e7da](https://github.com/ByteLandTechnology/flow-mcp/commit/591e7dae5f8fedfe13529a6f248f1449b8afb69b))

## [2.10.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.9.1...v2.10.0) (2026-12-08)


### Features

* support Flow front end build 20261207.00 ([06150df](https://github.com/ByteLandTechnology/flow-mcp/commit/06150df676371b95a514c2d580e15caa1504556e))


### Bug Fixes

* **build:** update serde_json to fix RUSTSEC-2026-0649 ([fb54eb7](https://github.com/ByteLandTechnology/flow-mcp/commit/fb54eb7edd8e362e932e61e309289cfd02418eaf))

## [2.9.1](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.9.0...v2.9.1) (2026-12-06)


### Bug Fixes

* stream media downloads with bounded memory ([#66](https://github.com/ByteLandTechnology/flow-mcp/issues/66)) ([97a30dd](https://github.com/ByteLandTechnology/flow-mcp/commit/97a30dd5b3bcffcb4e0972bec411808bc4ca4ca9))

## [2.9.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.8.0...v2.9.0) (2026-12-06)


### Features

* support Flow front end build 20261204.08 ([09b3f94](https://github.com/ByteLandTechnology/flow-mcp/commit/09b3f94e8724ff072466fd757f930fb00bfa4c6a))


### Bug Fixes

* **flow:** read the media status from the mapped key ([19143ba](https://github.com/ByteLandTechnology/flow-mcp/commit/19143babe02c60f749aac9640d39d4f11c825a7a))

## [2.8.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.7.0...v2.8.0) (2026-12-05)


### Features

* support Flow front end build 20261204.02 ([1cb5a59](https://github.com/ByteLandTechnology/flow-mcp/commit/1cb5a59e00d6e2824ab526abfcc1a7a3532c5af5))


### Bug Fixes

* **flow:** keep the media URL when the old size key matches ([516bb65](https://github.com/ByteLandTechnology/flow-mcp/commit/516bb6513db1abefd0037331df184f18df3b70e1))

## [2.7.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.6.0...v2.7.0) (2026-12-04)


### Features

* support Flow front end build 20261203.00 ([a332be7](https://github.com/ByteLandTechnology/flow-mcp/commit/a332be75d4a3626a814230ea403ef809bbd3b47c))


### Bug Fixes

* **flow:** bind the store again after a menu fallback ([ecab833](https://github.com/ByteLandTechnology/flow-mcp/commit/ecab833c84a26441686ec5ba6937bbfb87e2d6b3))
* **flow:** read cached queries from the query registry ([396aef2](https://github.com/ByteLandTechnology/flow-mcp/commit/396aef2685d6b263e856eb29006081eee2852841))
* **flow:** wait longer for the scene clip callback ([7c8f55e](https://github.com/ByteLandTechnology/flow-mcp/commit/7c8f55ef71cfe8924e922bfb0e9945ffb5fa37ca))

## [2.6.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.5.0...v2.6.0) (2026-12-03)


### Features

* **flow:** support Flow front end build 20261202.00 ([d34417e](https://github.com/ByteLandTechnology/flow-mcp/commit/d34417e55bf66ba988602f7cd77a5f25f9a271d7))

## [2.5.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.4.1...v2.5.0) (2026-12-02)


### Features

* **flow:** support Flow front end build 20261201.00 ([82594e5](https://github.com/ByteLandTechnology/flow-mcp/commit/82594e5d9771b200cd1bad225ff470dfda8fccaa))

## [2.4.1](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.4.0...v2.4.1) (2026-12-01)


### Bug Fixes

* **flow:** bound scene clip addition wait and confirm on timeout ([f10b1d7](https://github.com/ByteLandTechnology/flow-mcp/commit/f10b1d7627bf197c7f497df04a1027d68f859847))
* **flow:** fix character voice dialogs and slot actions ([96eacfb](https://github.com/ByteLandTechnology/flow-mcp/commit/96eacfb335ceda540d1e7914e38bf37a212bea88))

## [2.4.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.3.0...v2.4.0) (2026-12-01)


### Features

* support Flow front end build 20261129.06 ([47de826](https://github.com/ByteLandTechnology/flow-mcp/commit/47de8265ec7238fc8bbc182eda5ea77af8428a6d))

## [2.3.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.2.2...v2.3.0) (2026-11-28)


### Features

* add Claude Code, Codex, and Antigravity plugins ([04dbd43](https://github.com/ByteLandTechnology/flow-mcp/commit/04dbd43a700d0eb0faa79d5a58357750d438f5c6))


### Bug Fixes

* **flow:** wait for voice rows before selecting a voice ([894f059](https://github.com/ByteLandTechnology/flow-mcp/commit/894f0599f3468d5f1c4325590d7da14b897381f0))

## [2.2.2](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.2.1...v2.2.2) (2026-11-26)


### Bug Fixes

* **flow:** repair voice audition for base voices ([018f49b](https://github.com/ByteLandTechnology/flow-mcp/commit/018f49bcb390f9e0602563a01d15d21e19d8e1de))

## [2.2.1](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.2.0...v2.2.1) (2026-11-24)


### Bug Fixes

* improve Flow front end compatibility ([6301f6d](https://github.com/ByteLandTechnology/flow-mcp/commit/6301f6dedca874c7d64b95657e4114881992c2f0))

## [2.2.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.1.0...v2.2.0) (2026-11-23)


### Features

* upload local media to Flow projects ([f3e65ac](https://github.com/ByteLandTechnology/flow-mcp/commit/f3e65ac9d54dccedee376f081c5b970219342c41))


### Bug Fixes

* **build:** upgrade url to 2.5.9 ([f243783](https://github.com/ByteLandTechnology/flow-mcp/commit/f2437838b8f068aeab96e8d10c7c5f8653477c43))
* **flow:** bind the project store before status checks ([25e9f31](https://github.com/ByteLandTechnology/flow-mcp/commit/25e9f31ce9d935e83568ad80f387d225f288f5b5))
* **flow:** confirm custom voice saves ([7a90cf2](https://github.com/ByteLandTechnology/flow-mcp/commit/7a90cf29381c8dc0d2e56156c375f2e0e43518c0))
* **flow:** restore character reference uploads ([68f30e7](https://github.com/ByteLandTechnology/flow-mcp/commit/68f30e7c58ea45132988e44df1c9dbef6e3f727c))

## [2.1.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v2.0.0...v2.1.0) (2026-11-21)


### Features

* attach project characters to Flow Agent messages ([3fb9052](https://github.com/ByteLandTechnology/flow-mcp/commit/3fb9052569af74683804325852f79ad238d9c393))


### Bug Fixes

* **flow:** retry reads during project write confirmation ([83df6fd](https://github.com/ByteLandTechnology/flow-mcp/commit/83df6fd7439813dc1cede0f08571351043a1e39c))
* support Flow front end build 20261120.00 ([6b7d747](https://github.com/ByteLandTechnology/flow-mcp/commit/6b7d7470a25f2d157415423aa97fe2a4f0c63ba5))

## [2.0.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v1.4.0...v2.0.0) (2026-11-20)


### ⚠ BREAKING CHANGES

* add Flow Agent conversations with attachments

### Features

* add Flow Agent conversations with attachments ([765b0a9](https://github.com/ByteLandTechnology/flow-mcp/commit/765b0a9edab42f24c021d22ec3b354d6b261eb85))
* add Flow Agent project settings ([9cd663e](https://github.com/ByteLandTechnology/flow-mcp/commit/9cd663e8146a6e34e783f5ae3eee6d94246ade84))


### Bug Fixes

* **flow:** restore the manual prompt for generation ([9ddc30c](https://github.com/ByteLandTechnology/flow-mcp/commit/9ddc30ca9b644772d200b5fa57d4b9726a7c92df))
* **flow:** retry project reads during initialization ([6f29768](https://github.com/ByteLandTechnology/flow-mcp/commit/6f29768d92dc97f94ee446d7e2ee3a20010e8738))
* **flow:** support collection writes on build 20261118.14 ([024d2cd](https://github.com/ByteLandTechnology/flow-mcp/commit/024d2cdd71405f17ce2297aa0f4c369cfead9b44))
* limit media URL lookups for asset lists ([865d2db](https://github.com/ByteLandTechnology/flow-mcp/commit/865d2db279e5b32d5be0043142f3a10ba589dbb1))
* save character notes through the shared project store ([c4f61ef](https://github.com/ByteLandTechnology/flow-mcp/commit/c4f61ef583d36f09bad9051839ae3e87cf1329d4))

## [1.4.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v1.3.0...v1.4.0) (2026-11-19)


### Features

* check front end compatibility by operation ([571e1c8](https://github.com/ByteLandTechnology/flow-mcp/commit/571e1c82849a5f1a1edf3cc8691f3bf32bfb99d5))
* create, rename, and delete collections through the page ([4959a71](https://github.com/ByteLandTechnology/flow-mcp/commit/4959a71c245f682f4d0baf6f78c865f0d83b7490))
* rename tiles and move them out of collections through the menu ([dc985fb](https://github.com/ByteLandTechnology/flow-mcp/commit/dc985fb7ebef5cf1838eb60c31fa8ba767bcf3a8))
* use the project store for collections ([de64069](https://github.com/ByteLandTechnology/flow-mcp/commit/de64069613a3a4ebdaf42b223d72bf32f7433198))


### Bug Fixes

* **flow:** find the folder tile of an empty collection ([ffe11e4](https://github.com/ByteLandTechnology/flow-mcp/commit/ffe11e4f3aa51737d2946977676b73c9d3d7cd98))
* **flow:** scroll the real grid scroller to find a tile ([39bb8d7](https://github.com/ByteLandTechnology/flow-mcp/commit/39bb8d7463030d43b849ffc54166a240bdfaa29d))
* **flow:** send the mutation keys of the 2026-11-19 front end ([b23d9a8](https://github.com/ByteLandTechnology/flow-mcp/commit/b23d9a82d4968a2e7187ebec81d0cdfc5c7c6d5f))
* **flow:** skip objects that only inherit from Map ([def893e](https://github.com/ByteLandTechnology/flow-mcp/commit/def893e2e7f9520f395de9a235c5573693944720))

## [1.3.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v1.2.1...v1.3.0) (2026-11-18)


### Features

* **flow:** add custom voices, voice preview, and portrait replacement ([4d4930c](https://github.com/ByteLandTechnology/flow-mcp/commit/4d4930c9a08ce052c6ed9ad8434d9de665172c9e))
* **flow:** add the front end build label to store errors ([7171fda](https://github.com/ByteLandTechnology/flow-mcp/commit/7171fda290ce8ffd8060ff2027c2053589d92738))
* **flow:** report the store probe in flow_status ([cddfc08](https://github.com/ByteLandTechnology/flow-mcp/commit/cddfc08afd26a433b5461049035956162c9eadf9))
* **flow:** report trash attempts and block unknown front ends ([1bfce0e](https://github.com/ByteLandTechnology/flow-mcp/commit/1bfce0e270cba9f014a7d01272ed60c08b7d4dcc))
* **flow:** trash tiles through the tile menu of the page ([3eb773f](https://github.com/ByteLandTechnology/flow-mcp/commit/3eb773f1cf0580908b97669c1299257f226f7dbc))
* run background Chrome with a visible window by default ([9ad8c53](https://github.com/ByteLandTechnology/flow-mcp/commit/9ad8c53cf615f689b14f9484472bfbdf50059339))


### Bug Fixes

* **flow:** read tile media by shape on the 2026-11-16 front end ([ca19d22](https://github.com/ByteLandTechnology/flow-mcp/commit/ca19d22dd8e2573e60aba70cb8e4b700fb058caa))
* **flow:** send store mutations to the 2026-11-15 front end ([ca8bb74](https://github.com/ByteLandTechnology/flow-mcp/commit/ca8bb7471cbe2810af2a49584ced39746ee48026))
* **flow:** upload reference frames on the 2026-11-15 front end ([158db6b](https://github.com/ByteLandTechnology/flow-mcp/commit/158db6b11071b4ecb7359d03a2245d82f2dcd833))

## [1.2.1](https://github.com/ByteLandTechnology/flow-mcp/compare/v1.2.0...v1.2.1) (2026-11-17)


### Bug Fixes

* **flow:** read failure, length, and resolution fields of new tiles ([a30eb20](https://github.com/ByteLandTechnology/flow-mcp/commit/a30eb205646cd09dd27c444f3cd2299feec2de2d))
* **flow:** read media fields of the 2026-11-15 front end ([cf736c9](https://github.com/ByteLandTechnology/flow-mcp/commit/cf736c94d5d3499917dc23dd60e45d3a9eb138c6))
* **flow:** set video resolution and length after a model change ([6de1b59](https://github.com/ByteLandTechnology/flow-mcp/commit/6de1b59f0b4764a71d2dbe1a59adac471056eed9))

## [1.2.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v1.1.0...v1.2.0) (2026-11-17)


### Features

* serve mcp over streamable http with an optional token ([51aa90a](https://github.com/ByteLandTechnology/flow-mcp/commit/51aa90a7e8b7084538f415d48b20c7f0fc3d833d))

## [1.1.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v1.0.0...v1.1.0) (2026-11-17)


### Features

* add instance lock and cross-platform process control ([5d4c496](https://github.com/ByteLandTechnology/flow-mcp/commit/5d4c4964d848d42beb236a42f610739717bcd25b))
* **xtask:** run windows clippy with cargo xwin when available ([dc498fb](https://github.com/ByteLandTechnology/flow-mcp/commit/dc498fb5f14c27d5d1d50430bee8e5253fbbafbe))


### Bug Fixes

* **flow:** detect sign-in on windows when chrome locks cookies ([3beb2d7](https://github.com/ByteLandTechnology/flow-mcp/commit/3beb2d784e1b84c08e4b65c0eb4ce316c42d45aa))
* **flow:** stop serve on ctrl-c without waiting for stdin ([70ad788](https://github.com/ByteLandTechnology/flow-mcp/commit/70ad7881579bdb02ae35fc76568a5f1fe041ad29))

## [1.0.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v0.3.0...v1.0.0) (2026-11-17)


### ⚠ BREAKING CHANGES

* **flow:** add subcommands and validated runtime flags

### Features

* **flow:** add subcommands and validated runtime flags ([d328dd8](https://github.com/ByteLandTechnology/flow-mcp/commit/d328dd8ebffe8b33bcdd9c335d07c21e078d4d03))

## [0.3.0](https://github.com/ByteLandTechnology/flow-mcp/compare/v0.2.0...v0.3.0) (2026-11-16)


### Features

* add asset, collection, and download tools ([270a159](https://github.com/ByteLandTechnology/flow-mcp/commit/270a159674164929fb96aeca2683a12e08598c81))
* add Chrome CDP engine and sign-in tool ([b5202f7](https://github.com/ByteLandTechnology/flow-mcp/commit/b5202f7e4428142a64029209923f000bd9b557b9))
* add project store, job queue, and workspace tools ([91fdb50](https://github.com/ByteLandTechnology/flow-mcp/commit/91fdb50cc480a3fcc45abb94bc25d34ef8c34304))
* **flow:** add character entity and voice tools ([e48084f](https://github.com/ByteLandTechnology/flow-mcp/commit/e48084fdfb6c2c41e6285c3dbd11900914bf6bcb))
* **flow:** add generation, edit, scene, and video tools ([3560036](https://github.com/ByteLandTechnology/flow-mcp/commit/3560036d252091e1ed6ea212d25802b64f869506))
* **xtask:** add npm-pack and collect-licenses commands ([2aea199](https://github.com/ByteLandTechnology/flow-mcp/commit/2aea199476666c989e89142fcc6a91b7d2513aae))
* **xtask:** check lf line endings on svg files ([c9bcd50](https://github.com/ByteLandTechnology/flow-mcp/commit/c9bcd50e3c4c2ed5546e3cf9589d240a582dc3f2))

## Changelog
