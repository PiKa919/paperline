const samples = [
  ["Invoice", "Studio services", "#d8e7ff", "#234fe3", 900, 1140],
  ["Receipt", "Coffee shop", "#ffedd1", "#9d471c", 650, 1010],
  ["Letter", "Field notes", "#daf1df", "#136449", 900, 1140],
];
function documentArt(index) {
  const [, , , ink, width, height] = samples[index];
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  function rect(x, y, w, h, color) {
    ctx.fillStyle = color;
    ctx.fillRect(x, y, w, h);
  }
  function line(text, y, size = 28, x = 65, color = "#182033", face = "Arial") {
    ctx.fillStyle = color;
    ctx.font = size + "px " + face;
    ctx.fillText(text, x, y);
  }
  rect(0, 0, width, height, "#fff");
  if (index === 0) {
    rect(0, 0, width, 24, ink);
    line("FORMA STUDIO", 113, 43, 65, ink);
    line("INVOICE", 112, 37, 665);
    line("24 Fern Road", 175);
    line("Portland, OR 97205", 215);
    line("No. 0142", 174, 26, 665);
    line("May 8, 2026", 215, 26, 665);
    line("Bill to", 328, 29, 65, ink);
    line("Maya Chen", 377, 34);
    line("182 Linden Street", 425);
    line("Seattle, WA 98101", 465);
    rect(65, 552, 770, 60, ink);
    line("Description", 592, 27, 88, "white");
    line("Amount", 592, 27, 690, "white");
    ["Brand identity", "Illustration", "Layout design"].forEach((s, i) => {
      line(s, 681 + i * 74, 28, 88);
      line(["$950.00", "$320.00", "$180.00"][i], 681 + i * 74, 28, 678);
      rect(65, 704 + i * 74, 770, 2, "#d9e0ec");
    });
    line("Total", 942, 34, 465, ink);
    line("$1,450.00", 942, 34, 655, ink);
    line("Thank you for working with us.", 1060, 24);
  } else if (index === 1) {
    const mono = (s, y, n = 26, x = 50) =>
      line(s, y, n, x, "#241c15", "Courier New");
    line("WILLOW", 96, 64, 195, ink);
    mono("COFFEE ROASTERS", 145, 29, 192);
    mono("18 Orchard Lane, Portland", 207, 25, 134);
    mono("2026-05-06   09:42", 263, 26, 175);
    [309, 605, 830].forEach((y) => rect(50, y, 550, 3, "#3d332a"));
    [
      "Oat latte",
      "Flat white",
      "Almond croissant",
      "Subtotal",
      "Tax",
      "TOTAL",
    ].forEach((s, i) => {
      const y = 380 + i * 80;
      mono(s, y, 29);
      mono(
        ["$5.00", "$4.50", "$4.00", "$13.50", "$1.08", "$14.58"][i],
        y,
        29,
        475,
      );
    });
    mono("Thank you!", 910, 30, 233);
  } else {
    line("Field Notes", 135, 75, 65, ink, "Georgia");
    rect(65, 182, 770, 4, ink);
    line("North Coast Botanical Society", 235, 29, 65, ink);
    line("June 12, 2026", 235, 26, 651);
    [
      "Dear members,",
      "",
      "Our summer walk begins at the old stone bridge",
      "at nine on Saturday morning. Follow the river",
      "path until you reach the wildflower meadow.",
      "",
      "Bring a notebook, water and a light jacket.",
      "We will stop at the orchard for lunch before",
      "returning through the cedar grove.",
      "",
      "See you on the trail,",
      "Elena Morris",
    ].forEach((s, i) => line(s, 349 + i * 54, 32, 65, "#192c28", "Georgia"));
  }
  return canvas;
}
export function examples(open) {
  samples.forEach(([name, subject, color], i) => {
    const button = document.createElement("button");
    button.className = "sample";
    button.innerHTML =
      '<span class="thumb"></span><span>' +
      name +
      "<small>" +
      subject +
      '</small></span><i data-icon="right"></i>';
    button.style.setProperty("--shade", color);
    const canvas = documentArt(i);
    button.firstChild.append(canvas);
    button.onclick = () =>
      canvas.toBlob((blob) =>
        open(new File([blob], name + ".png", { type: "image/png" })),
      );
    document.querySelector("#examples").append(button);
  });
}
