const PROFILE = {
  name: "Tên của bạn",
  role: "Học sinh THPT",
  direction: "Định hướng Cơ điện tử máy tính",
  location: "Thêm khu vực của bạn",
  avatar: "",
  intro:
    "Mình tò mò về cách phần cứng và phần mềm kết hợp để tạo nên những cỗ máy hữu ích. Đây là nơi ghi lại hành trình học hỏi, thử nghiệm và biến ý tưởng thành sản phẩm.",
  email: "",
};

const PROJECTS = [
  {
    number: "01",
    title: "Dự án đang cập nhật",
    description:
      "Thêm một dự án bạn đã thực hiện: vấn đề, cách bạn giải quyết và điều bạn học được.",
    tags: ["Tên công nghệ", "Vai trò của bạn"],
    kind: "Dự án cá nhân",
  },
  {
    number: "02",
    title: "Ý tưởng tiếp theo",
    description:
      "Dành chỗ cho thử nghiệm, mô hình hoặc sản phẩm tiếp theo trong hành trình của bạn.",
    tags: ["Đang khám phá", "Prototype"],
    kind: "Đang lên ý tưởng",
  },
  {
    number: "03",
    title: "Góc sáng tạo",
    description:
      "Có thể thay nội dung này bằng bài tập thú vị, hoạt động nhóm hoặc một điều bạn tự hào.",
    tags: ["Khám phá", "Thực hành"],
    kind: "Sắp ra mắt",
  },
];

const SKILLS = [
  { name: "Lập trình", note: "Logic · tư duy giải quyết vấn đề", icon: "⌘" },
  { name: "Điện tử", note: "Mạch điện · cảm biến · tín hiệu", icon: "⌁" },
  { name: "Cơ khí", note: "Cấu tạo · mô hình · thiết kế", icon: "◈" },
  { name: "Toán & vật lý", note: "Nền tảng cho những hệ thống thông minh", icon: "∑" },
];

const SOCIAL_LINKS = [
  { label: "GitHub", href: "" },
  { label: "LinkedIn", href: "" },
  { label: "Facebook", href: "" },
];

const ArrowUpRight = () => (
  <svg aria-hidden="true" viewBox="0 0 20 20" fill="none">
    <path d="M5.5 14.5 14 6m0 0H6m8 0v8" />
  </svg>
);

function Avatar() {
  if (PROFILE.avatar) {
    return <img className="avatar-image" src={PROFILE.avatar} alt={`Ảnh đại diện ${PROFILE.name}`} />;
  }

  return (
    <div className="avatar-placeholder" aria-label="Vị trí ảnh đại diện">
      <span className="avatar-orbit avatar-orbit-one" />
      <span className="avatar-orbit avatar-orbit-two" />
      <svg aria-hidden="true" viewBox="0 0 96 96" fill="none">
        <circle cx="48" cy="35" r="15" />
        <path d="M20 80c2.8-16.2 12.5-24.3 28-24.3S73.2 63.8 76 80" />
        <path d="M34 34c1.8-8.3 6.4-12.5 14-12.5S60.2 25.7 62 34" />
      </svg>
      <span className="avatar-caption">YOUR PHOTO</span>
    </div>
  );
}

function SectionHeading({ index, eyebrow, title, description }) {
  return (
    <div className="section-heading">
      <div>
        <p className="eyebrow">
          <span>{index}</span> {eyebrow}
        </p>
        <h2>{title}</h2>
      </div>
      {description && <p className="section-description">{description}</p>}
    </div>
  );
}

function App() {
  const socialLinks = SOCIAL_LINKS.filter((link) => link.href.trim());

  return (
    <div className="site-shell">
      <div className="ambient ambient-one" aria-hidden="true" />
      <div className="ambient ambient-two" aria-hidden="true" />
      <div className="ambient ambient-three" aria-hidden="true" />
      <div className="noise" aria-hidden="true" />

      <header className="site-header">
        <a className="wordmark" href="#home" aria-label="Về đầu trang">
          <span className="wordmark-mark">m.</span>
          <span className="wordmark-copy">
            <strong>PORTFOLIO</strong>
            <small>PERSONAL SPACE · 2026</small>
          </span>
        </a>
        <nav className="navigation glass" aria-label="Điều hướng chính">
          <a href="#about">Giới thiệu</a>
          <a href="#journey">Định hướng</a>
          <a href="#work">Dự án</a>
          <a className="nav-contact" href="#contact">
            Kết nối <ArrowUpRight />
          </a>
        </nav>
      </header>

      <main>
        <section className="hero section-wrap" id="home">
          <div className="hero-copy">
            <p className="eyebrow hero-eyebrow">
              <span className="live-dot" /> MỘT HÀNH TRÌNH ĐANG MỞ
            </p>
            <h1>
              Xin chào,
              <br />
              mình là <span className="name-highlight">{PROFILE.name}</span>
              <span className="period">.</span>
            </h1>
            <p className="hero-lede">
              Học sinh THPT với một mục tiêu rõ ràng: theo đuổi{" "}
              <span>Cơ điện tử máy tính</span> và tạo nên những điều có ích.
            </p>
            <div className="hero-actions">
              <a className="button button-primary" href="#work">
                Khám phá hành trình <ArrowUpRight />
              </a>
              <a className="button button-quiet" href="#about">
                Tìm hiểu về mình <span aria-hidden="true">↓</span>
              </a>
            </div>
            <div className="hero-footnote">
              <span className="mono">01 / 04</span>
              <span className="footnote-line" />
              <span>Học hỏi · thử nghiệm · tiến lên</span>
            </div>
          </div>

          <aside className="profile-card glass-card" aria-label="Tóm tắt hồ sơ">
            <div className="card-topline">
              <span className="mono">PROFILE / 001</span>
              <span className="card-status"><i /> OPEN TO LEARN</span>
            </div>
            <div className="profile-card-main">
              <div className="avatar-frame">
                <Avatar />
                <span className="avatar-corner avatar-corner-one" />
                <span className="avatar-corner avatar-corner-two" />
              </div>
              <div className="profile-name">
                <p className="mono">HELLO, WORLD</p>
                <h2>{PROFILE.name}</h2>
                <p>{PROFILE.role}</p>
              </div>
            </div>
            <div className="profile-divider" />
            <div className="profile-facts">
              <div>
                <span className="fact-label">ĐANG HỌC</span>
                <span className="fact-value">{PROFILE.role}</span>
              </div>
              <div>
                <span className="fact-label">HƯỚNG ĐẾN</span>
                <span className="fact-value">{PROFILE.direction}</span>
              </div>
              <div>
                <span className="fact-label">Ở ĐÂU</span>
                <span className="fact-value">{PROFILE.location}</span>
              </div>
            </div>
            <div className="profile-card-footer">
              <span>CURIOUS BY NATURE</span>
              <span className="footer-spark">✳</span>
            </div>
          </aside>

          <div className="hero-coordinate mono" aria-hidden="true">
            A PLACE FOR IDEAS
          </div>
          <div className="scroll-cue mono" aria-hidden="true">
            SCROLL TO EXPLORE <span>↓</span>
          </div>
        </section>

        <section className="section-wrap about-section" id="about">
          <SectionHeading index="01" eyebrow="MỘT CHÚT VỀ MÌNH" title="Bắt đầu từ sự tò mò." />
          <div className="about-grid">
            <p className="about-lede">
              Mình tin rằng những ý tưởng thú vị nhất thường nằm ở giao điểm giữa{" "}
              <span>con người, máy móc và trí tưởng tượng.</span>
            </p>
            <div className="about-detail glass-card">
              <div className="detail-icon">✳</div>
              <div>
                <p className="mono">MÌNH ĐANG TÌM HIỂU</p>
                <p>{PROFILE.intro}</p>
              </div>
            </div>
          </div>
        </section>

        <section className="section-wrap journey-section" id="journey">
          <SectionHeading
            index="02"
            eyebrow="ĐƯỜNG ĐẾN PHÍA TRƯỚC"
            title="Học hôm nay, chế tạo ngày mai."
            description="Một mục tiêu lớn được tạo nên từ nhiều bước nhỏ — đây là hướng đi mình đang kiên trì theo đuổi."
          />
          <div className="journey-panel glass-card">
            <div className="journey-track" aria-hidden="true">
              <span className="track-node is-current" />
              <span className="track-line" />
              <span className="track-node is-next" />
            </div>
            <div className="journey-stages">
              <article className="journey-stage">
                <div className="stage-top">
                  <span className="stage-index mono">NOW · 01</span>
                  <span className="stage-pill">HIỆN TẠI</span>
                </div>
                <h3>Nền tảng vững chắc</h3>
                <p>
                  Hoàn thành THPT, nuôi dưỡng tư duy khoa học và dành thời gian thực hành những
                  điều mình tò mò.
                </p>
                <div className="stage-tags">
                  <span>Toán</span><span>Vật lý</span><span>Tự học</span>
                </div>
              </article>
              <article className="journey-stage">
                <div className="stage-top">
                  <span className="stage-index mono">NEXT · 02</span>
                  <span className="stage-pill stage-pill-muted">MỤC TIÊU</span>
                </div>
                <h3>Cơ điện tử máy tính</h3>
                <p>
                  Theo đuổi ngành học kết nối cơ khí, điện tử và máy tính — nơi phần mềm có thể
                  khiến thế giới vật lý chuyển động.
                </p>
                <div className="stage-tags">
                  <span>Robotics</span><span>Embedded</span><span>Design</span>
                </div>
              </article>
            </div>
            <div className="journey-watermark mono" aria-hidden="true">LEARN / MAKE / REPEAT</div>
          </div>
        </section>

        <section className="section-wrap work-section" id="work">
          <SectionHeading
            index="03"
            eyebrow="THỬ NGHIỆM & THỰC HÀNH"
            title="Ý tưởng thành trải nghiệm."
            description="Không gian để ghi lại các dự án, bài tập và thử nghiệm của bạn. Hãy thay nội dung mẫu bằng sản phẩm thật."
          />
          <div className="project-grid">
            {PROJECTS.map((project) => (
              <article className="project-card glass-card" key={project.number}>
                <div className="project-card-top">
                  <span className="project-number mono">{project.number}</span>
                  <span className="project-kind">{project.kind}</span>
                  <span className="project-arrow"><ArrowUpRight /></span>
                </div>
                <div className="project-art" aria-hidden="true">
                  <div className="art-grid" />
                  <div className={`art-orbit art-orbit-${project.number}`}>
                    <span />
                  </div>
                  <span className="art-code mono">IDEA → BUILD</span>
                </div>
                <div className="project-content">
                  <h3>{project.title}</h3>
                  <p>{project.description}</p>
                  <div className="project-tags">
                    {project.tags.map((tag) => <span key={tag}>{tag}</span>)}
                  </div>
                </div>
              </article>
            ))}
          </div>
        </section>

        <section className="section-wrap skills-section">
          <div className="skills-intro">
            <p className="eyebrow"><span>04</span> BỘ CÔNG CỤ ĐANG MỞ RỘNG</p>
            <h2>Những điều mình muốn hiểu sâu hơn.</h2>
            <p className="section-description">
              Thay các chủ đề bên dưới bằng kỹ năng hoặc lĩnh vực bạn đang học.
            </p>
          </div>
          <div className="skills-grid">
            {SKILLS.map((skill, index) => (
              <article className="skill-card glass" key={skill.name}>
                <div className="skill-card-top">
                  <span className="skill-icon">{skill.icon}</span>
                  <span className="mono">0{index + 1}</span>
                </div>
                <h3>{skill.name}</h3>
                <p>{skill.note}</p>
                <span className="skill-card-line" />
              </article>
            ))}
          </div>
        </section>

        <section className="section-wrap contact-section" id="contact">
          <div className="contact-card glass-card">
            <div className="contact-decoration" aria-hidden="true">
              <span /><span /><span />
            </div>
            <p className="eyebrow"><span>05</span> GỬI MỘT LỜI CHÀO</p>
            <h2>
              Ý tưởng hay bắt đầu
              <br />
              từ một cuộc trò chuyện<span className="period">.</span>
            </h2>
            <p className="contact-copy">
              Nếu bạn muốn trao đổi về học tập, dự án hoặc những ý tưởng thú vị, mình rất vui được
              kết nối.
            </p>
            {PROFILE.email ? (
              <a className="button button-primary" href={`mailto:${PROFILE.email}`}>
                Gửi email cho mình <ArrowUpRight />
              </a>
            ) : (
              <span className="button button-disabled" aria-label="Thêm email của bạn trong PROFILE">
                Thêm email của bạn trong PROFILE <span aria-hidden="true">↗</span>
              </span>
            )}
            {socialLinks.length > 0 && (
              <div className="social-links" aria-label="Mạng xã hội">
                {socialLinks.map((link) => (
                  <a href={link.href} key={link.label} target="_blank" rel="noreferrer">
                    {link.label} <ArrowUpRight />
                  </a>
                ))}
              </div>
            )}
          </div>
        </section>
      </main>

      <footer className="site-footer section-wrap">
        <a className="wordmark footer-wordmark" href="#home">
          <span className="wordmark-mark">m.</span>
          <span className="wordmark-copy">
            <strong>{PROFILE.name}</strong>
            <small>MADE WITH CURIOSITY</small>
          </span>
        </a>
        <p className="mono">HỌC MỘT CHÚT · TIẾN MỘT BƯỚC</p>
        <a className="back-top mono" href="#home">LÊN ĐẦU TRANG ↑</a>
      </footer>
    </div>
  );
}

export default App;
