# GRKit

[English](README.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | ไทย

[![Tests](https://github.com/ahonn/grkit/actions/workflows/tests.yml/badge.svg)](https://github.com/ahonn/grkit/actions/workflows/tests.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)

GRKit เพิ่มฟิล์มลุค การครอปภาพแบบ XPan และสัดส่วนอื่น ๆ ตราประทับวันที่ แสงฟุ้ง และเกรนให้กับ RICOH GR III, GR IIIx และ GR IV โดยทำงานจากการ์ดและไม่เขียนข้อมูลลงในเฟิร์มแวร์ แค่ถอดการ์ดออก กล้องก็กลับมาทำงานเหมือนเดิม

<p>
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-root.jpg" alt="หน้า GRKit ในเมนู ADJ" width="49%">
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-menu.jpg" alt="ส่วน GRKit ในแท็บ Customize ของ MENU" width="49%">
</p>

ภาพ: [MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/), [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/)

## ฟีเจอร์

ขณะถ่ายภาพ ให้กดก้าน ADJ แล้วเลือก GRK ซึ่งเป็นรายการที่ 6

- **Film Look**: ใช้ฟิล์มลุคอย่าง Portra 400 และ Tri-X 400 พร้อมดูตัวอย่างแบบเรียลไทม์ หรือใช้ LUT และพรีเซ็ต Lightroom ของคุณเอง ([แหล่งที่มา](effects/NOTICE.md))
- **Framing**: ถ่ายภาพในสัดส่วน XPan, 2.35:1, 16:9, 4:3, 5:4, 7:6, 1:1 หรือ 3:4 หรือเลือกแสดงเฉพาะเส้นกรอบภาพ
- **Crop**: ครอป 35, 40, 50 หรือ 70 mm (50 ถึง 100 mm บน GR IIIx)
- **Guides**: เส้นแบ่งภาพเป็นสามส่วน เส้นกึ่งกลาง สัดส่วนทองคำ เส้นทแยงมุม เกลียวทองคำ หรือสมมาตรแบบไดนามิก
- **Date Imprint**: ประทับวันที่บนภาพได้ 3 แบบ ได้แก่ แบบคลาสสิก แบบจุดเหมือน GR1s และแบบ GR II
- **Glow**: เพิ่มแสงฟุ้งแบบบลูมและขอบเรืองแสงแบบฟิล์ม (ฮาเลชัน) รอบจุดที่สว่างจ้า
- **Border**: ใส่ขอบสีขาวหรือสีดำรอบภาพ เลือกได้ทั้งขอบบาง ขอบกว้าง หรือขอบแบบภาพถ่ายอินสแตนท์
- **Grain**: เกรนฟิล์มปรับได้ 4 ระดับความเข้มและ 4 ขนาด เลือกได้ระหว่างเกรนที่กล้องสร้างกับสองสไตล์ฟิล์ม Print และ Slide ที่จำลองเกรนของภาพอัดบนกระดาษจากฟิล์มเนกาทีฟสี หรือของฟิล์มสไลด์ โดยอิงแบบจำลองเกรนของ [spektrafilm](https://github.com/andreavolpato/spektrafilm)
- **Flash**: ชดเชยแฟลช คำนวณแสงแฟลชจากระยะวัตถุ และทำฉากหลังให้มืดลง สำหรับแฟลชบนฮอตชู
- **Wireless Transfer**: ส่งรูปที่จองไว้บนกล้องไปยังคอมพิวเตอร์ด้วย [LocalSend](https://localsend.org) ผ่าน Wi-Fi ที่บ้าน หรือด้วย AirDrop ไปยัง Mac
- **Recipes**: บันทึกลุคพร้อมการตั้งค่ากล้องเป็นสูตรสีของคุณเอง หรือเพิ่มสูตรสีจาก [grkit.app](https://grkit.app) แล้วสลับไปใช้สูตรนั้นได้ในขั้นตอนเดียว

หลังเปิดกล้อง GRKit ใช้เวลาโหลดประมาณ 8–10 วินาที โดยจะใช้เวลานานขึ้นบน GR IV หรือเมื่อเปิดกล้องครั้งแรกหลังติดตั้งหรืออัปเดต ระหว่างโหลด กล้องจะใช้ค่าที่ตั้งไว้ในตัวกล้อง การตั้งค่าทั้งหมดของ GRKit อยู่ในส่วน GRKit ท้ายแท็บ Customize ใน MENU หากอยากเขียนโมดูลเอง ดู[คู่มือการเขียนโมดูล](docs/modules.md)

**Fast start:** เมื่อใช้ [fast-boot firmware](resources/FASTBOOT.th.md) เสริม GRKit ตัวเดียวกันนี้จะโหลดขึ้นมาอย่างรวดเร็วหลังเปิดเครื่อง คุณสร้างได้เองที่หน้า [Fast start page](https://grkit.app/th/fastboot/) ของ grkit.app จากเฟิร์มแวร์ทางการของ Ricoh และติดตั้งในรูปแบบการอัปเดตเฟิร์มแวร์ ตัว GRKit เองจะไม่มีการเขียนข้อมูลลงในเฟิร์มแวร์

## กล้องที่รองรับ

| กล้อง | ทดสอบกับกล้องจริงแล้ว | รองรับ |
| --- | --- | --- |
| GR III, GR III HDF | 2.10, 2.20 | 2.21 |
| GR IIIx, GR IIIx HDF | 1.60, 1.70 | 1.71 |
| GR IV, GR IV HDF | 1.11, 1.20 | 1.21 |
| GR IV Monochrome | 1.00 | 1.10, 1.11 |

บน GR IV Monochrome ฟิล์มลุคจะแสดงเฉพาะลุคขาวดำ ไม่รองรับกล้องรุ่นอื่นและเฟิร์มแวร์เวอร์ชันอื่น หาก GRKit ไม่โหลดบนกล้องที่รองรับ ให้ดู[คู่มือการดัมป์เฟิร์มแวร์](resources/DUMP.th.md)

> [!WARNING]
> GRKit ยังอยู่ในขั้นทดลอง ผู้ใช้ต้องรับความเสี่ยงเอง
> การติดตั้งจะเปิดการตั้งค่าสคริปต์จากการ์ด SD ของกล้อง และการตั้งค่านี้จะเปิดค้างไว้จนกว่าจะปิดเอง หาก GRKit ทำงานผิดพลาด กล้องอาจค้างตอนเปิดเครื่อง จึงควรอ่าน[คู่มือการกู้คืน](resources/RECOVERY.th.md) ก่อน

## การติดตั้ง

เลือกรุ่นกล้อง โมดูล และเอฟเฟกต์ที่ต้องการบน [grkit.app](https://grkit.app) แล้วเลือกวิธีใดวิธีหนึ่ง:

- **เขียนลงการ์ด SD** ผ่าน Chrome หรือ Edge บนคอมพิวเตอร์ คุณยังใช้เว็บไซต์นี้อัปเดตหรือถอนการติดตั้ง GRKit รวมถึงเพิ่มหรือลบโมดูลและเอฟเฟกต์ได้
- **ดาวน์โหลด GRKit.zip** แล้วทำตามคู่มือ PDF ในไฟล์ ZIP ([GR III และ GR IIIx](resources/INSTALLATION.md), [GR IV](resources/INSTALLATION-GR4.md))

ครั้งแรกที่ใช้งาน ให้กดปุ่ม MENU ค้างไว้ขณะเปิดกล้อง หากอัปเดตจากไฟล์ ZIP ให้แทนที่โฟลเดอร์ `SCRIPT` บนการ์ด การตั้งค่าของคุณจะยังอยู่ในโฟลเดอร์ `GRKIT` การฟอร์แมตการ์ดจะลบ GRKit ออก จึงควรคัดลอก `GRKIT` ไปไว้ในคอมพิวเตอร์ก่อนฟอร์แมต

ถ้า GRK ไม่ขึ้น ให้ดูคำถามที่พบบ่อยบน [grkit.app](https://grkit.app) หากยังแก้ปัญหาไม่ได้ ให้แนบไฟล์ `GRKIT/REPORT.TXT`, `GRKIT/BOOT.TXT` และ `SCRIPT/GRKIT/INSTALL.ERR` (ถ้ามี) ใน[รายงานอุปกรณ์](https://github.com/ahonn/grkit/issues/new?template=device-report.yml)

## บิลด์จากซอร์สโค้ด

สิ่งที่ต้องใช้คือ Rust เวอร์ชัน 1.99 ขึ้นไป, Clang และ LLD ที่รองรับ ARM และไฟล์เฟิร์มแวร์ทางการของ RICOH ซึ่งไม่ได้รวมไว้ในคลังโค้ดนี้

```sh
cargo install --path crates/grkit-cli --locked
grkit effects build --source effects --out build/effects
grkit build --target gr3-2.10 --firmware firmware/fwdc239b.bin --out build/runtime
for module in modules/*/; do grkit module build --dir "$module" --out "build/modules/$(basename "$module").GRM"; done
sh .github/scripts/install-guide-tools.sh build/guide-tools
sh .github/scripts/build-guides.sh grkit build/guide-tools build/guides
grkit package --single-build --build build/runtime --effects build/effects $(for m in build/modules/*.GRM; do printf -- '--module %s ' "$m"; done) \
  --guide build/guides/gr3/en.pdf --out dist/GRKit.zip
grkit verify --single-build dist/GRKit.zip
```

ถ้าใช้กล้องรุ่นอื่น ต้องการใช้โมดูลน้อยลง หรือต้องการคู่มือภาษาอื่น ให้ดูที่ [Build packages](CONTRIBUTING.md#build-packages)

## การมีส่วนร่วม

ดู [CONTRIBUTING.md](CONTRIBUTING.md) ส่งรายงานการใช้งานกับกล้องของคุณมาได้เลย ไม่ว่า GRKit จะทำงานหรือไม่ โดยเฉพาะถ้าใช้เฟิร์มแวร์ที่ยังไม่เคยทดสอบกับกล้องจริง แจ้งปัญหาหรือถามคำถามผ่าน[แบบฟอร์มขอความช่วยเหลือ](https://tally.so/r/Z9jRgB) หรือไปที่[บอร์ดรับฟังความคิดเห็น](https://grkit.userjot.com) เพื่อเสนอฟีเจอร์และโหวตให้ฟีเจอร์ที่อยากได้ นอกจากนี้ยังสนับสนุนโปรเจกต์ได้ด้วยการ[เลี้ยงกาแฟผู้พัฒนา](https://buymeacoffee.com/yuexunjiang)

## เอกสาร

- [สถาปัตยกรรม](docs/architecture.md)
- [การเขียนโมดูล](docs/modules.md) และ [คู่มืออ้างอิงโมดูล](docs/module-reference.md)
- [เฟิร์มแวร์บูตเร็ว](docs/fastboot.md): อินเทอร์เฟซสำหรับสคริปต์บนการ์ด SD
- [ขั้นตอนการออกรุ่น](docs/releasing.md)
- [เอฟเฟกต์](effects/README.md)
- [เว็บไซต์](web/README.md)

## สัญญาอนุญาต

โค้ดอยู่ภายใต้ [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only) หากคุณแจกจ่ายเวอร์ชันที่แก้ไขแล้วหรือเปิดให้ผู้อื่นใช้เวอร์ชันนั้นผ่านเครือข่าย คุณต้องเผยแพร่ซอร์สโค้ดของเวอร์ชันนั้นภายใต้สัญญาอนุญาตเดียวกัน แต่ละแพ็กเกจมีไฟล์ `LICENSES.md` ที่ระบุสัญญาอนุญาตของไฟล์ในแพ็กเกจ

- เอฟเฟกต์ต่าง ๆ อยู่ภายใต้ CC BY-SA 4.0 หรือ MIT ดูที่ [effects/NOTICE.md](effects/NOTICE.md)
- ข้อความในเมนูและไลฟ์วิวใช้ [Roboto Condensed](https://github.com/googlefonts/roboto-classic) ภายใต้ [SIL Open Font License 1.1](crates/grkit-core/assets/RobotoCondensed-LICENSE.txt)
- โค้ดสำหรับปรับค่าเอฟเฟกต์ดัดแปลงมาจาก [gr3-film-mods](https://github.com/idontknownihil/gr3-film-mods) ภายใต้ [MIT License](crates/grkit-core/GR3_FILM_MODS_LICENSE.txt)

RICOH และ GR เป็นเครื่องหมายการค้าของ Ricoh Company, Ltd. ชื่อฟิล์มแต่ละชื่อเป็นเครื่องหมายการค้าของเจ้าของชื่อนั้น GRKit เป็นโครงการอิสระและไม่มีความเกี่ยวข้องกับ Ricoh หรือผู้ผลิตฟิล์มรายใด สัญญาอนุญาต AGPL ไม่ครอบคลุมชื่อ GRKit โลโก้ และไอคอนแอป ห้ามนำสิ่งเหล่านี้ไปใช้กับเวอร์ชันหรือแอปของคุณเอง
